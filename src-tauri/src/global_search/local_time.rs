// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! 本地时区偏移与公历换算。
//!
//! Everything 兼容搜索语法层的日期算子（`dm:` / `datemodified:`）按**本地时区**
//! 解释 —— 「今天」指本地日历的今天，不是 UTC 日历的今天。本模块只提供两件事：
//!
//! 1. 本地时区相对 UTC 的偏移分钟数（东为正，例如 UTC+8 = 480）；
//! 2. 公历日期 ↔ 天序号（1970-01-01 = 0）的换算（Howard Hinnant 算法）。
//!
//! 刻意**不引入 chrono / time 之类的第三方日期库**：本项目要离线构建，临时加
//! 依赖会带来「取不到 crate」的风险；Win32 的 `GetLocalTime` 与 Unix 的
//! `localtime_r` 已经够用。
//!
//! FORK-MODIFICATION 2026-12-18（批次 83）：Everything 兼容搜索语法层新建。

/// 本地时区相对 UTC 的偏移分钟数（东为正，例如 UTC+8 = 480）。
///
/// 取不到时退化为 0（UTC）—— 宁可日期算子整体偏移一次，也不要让整条查询失效。
pub(super) fn local_utc_offset_minutes(now_ms: u64) -> i32 {
    platform_offset_minutes(now_ms)
}

/// Windows：本地墙上时钟与 UTC 墙上时钟之差就是时区偏移。
#[cfg(windows)]
fn platform_offset_minutes(_now_ms: u64) -> i32 {
    use windows_sys::Win32::Foundation::SYSTEMTIME;
    use windows_sys::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};

    let mut local_time: SYSTEMTIME = unsafe { std::mem::zeroed() };
    let mut utc_time: SYSTEMTIME = unsafe { std::mem::zeroed() };
    // `windows_targets::link!` 生成的签名在不同版本里返回 `()` 或 `Result<()>`，
    // 两种都用 `let _ =` 兼容，避免上游改返回值类型就把这里编译挂掉。
    let _ = unsafe { GetLocalTime(&mut local_time) };
    let _ = unsafe { GetSystemTime(&mut utc_time) };
    if local_time.wYear == 0 || utc_time.wYear == 0 {
        return 0;
    }

    // 直接比「本地墙上时钟」与「UTC 墙上时钟」——两次取时落在同一时刻，
    // 差值就是时区偏移。
    //
    // **不能**拿 `now_ms` 去减本地时钟：调用方传的 `now_ms` 可能是测试用的
    // 假时间（与真实当前时间差好几个月），那样算出来的偏移是几十万分钟。
    let difference =
        system_time_to_epoch_seconds(&local_time) - system_time_to_epoch_seconds(&utc_time);
    // 四舍五入到整分钟（取秒时可能差 1 秒）。
    ((difference + 30) / 60) as i32
}

/// `SYSTEMTIME` ⇒ 自纪元起的秒数。
#[cfg(windows)]
fn system_time_to_epoch_seconds(
    system_time: &windows_sys::Win32::Foundation::SYSTEMTIME,
) -> i64 {
    days_from_civil(
        i64::from(system_time.wYear),
        u32::from(system_time.wMonth),
        u32::from(system_time.wDay),
    ) * 86_400
        + i64::from(system_time.wHour) * 3_600
        + i64::from(system_time.wMinute) * 60
        + i64::from(system_time.wSecond)
}

/// Unix：`localtime_r` 拿到本地分解时间，再用 `mktime`（`tm_isdst = -1` 让 libc
/// 自己判断夏令时）折回纪元秒。
#[cfg(unix)]
fn platform_offset_minutes(now_ms: u64) -> i32 {
    unsafe {
        let seconds: libc::time_t = (now_ms / 1_000) as libc::time_t;
        let mut broken: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&seconds as *const libc::time_t, &mut broken).is_null() {
            return 0;
        }
        broken.tm_isdst = -1;
        let local = libc::mktime(&mut broken);
        if local == -1 {
            return 0;
        }
        ((local - seconds) / 60) as i32
    }
}

/// 其它平台：退化为 UTC。
#[cfg(not(any(windows, unix)))]
fn platform_offset_minutes(_now_ms: u64) -> i32 {
    0
}

/// 公历日期 → 天序号（1970-01-01 = 0）。
///
/// Howard Hinnant 的 `days_from_civil`，纯整数、无平台依赖。
pub(super) fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let month = month.clamp(1, 12) as i64;
    let day = day.clamp(1, days_in_month(year, month as u32)) as i64;
    let shifted_year = if month <= 2 { year - 1 } else { year };
    // Rust 的整数除法向零取整，要拿「向下取整除」得先把负数往前挪一格。
    let era = if shifted_year >= 0 {
        shifted_year
    } else {
        shifted_year - 399
    } / 400;
    let year_of_era = shifted_year - era * 400;
    let shifted_month = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era =
        year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// 天序号 → 公历日期（年、月、日）。
///
/// `days_from_civil` 的逆运算。
pub(super) fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let shifted = days + 719_468;
    let era = if shifted >= 0 {
        shifted
    } else {
        shifted - 146_096
    } / 146_097;
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * shifted_month + 2) / 5 + 1) as u32;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    } as u32;
    let year = if month <= 2 { year + 1 } else { year };
    (year, month, day)
}

/// 某年某月的天数（闰年规则：4 年一闰、百年不闰、四百年再闰）。
pub(super) fn days_in_month(year: i64, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_day_is_zero() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
    }

    #[test]
    fn known_days_from_civil() {
        // 1970-01-01 = 0。
        // 2000-01-01 = 前 30 年（其中 7 个闰日）= 10_957 天；
        // 2026-12-18 = 20_805 天（已用 `Date.UTC` 独立核对过）。
        assert_eq!(days_from_civil(2000, 1, 1), 10_957);
        assert_eq!(days_from_civil(2026, 12, 18), 20_805);
        assert_eq!(days_from_civil(1969, 12, 31), -1);
    }

    #[test]
    fn civil_from_days_inverts_days_from_civil() {
        for days in [-25_000i64, -1, 0, 1, 10_957, 20_805, 40_000] {
            let (year, month, day) = civil_from_days(days);
            assert_eq!(days_from_civil(year, month, day), days);
        }
    }

    #[test]
    fn leap_years_are_handled() {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(days_in_month(1900, 2), 28);
        assert_eq!(days_in_month(2000, 2), 29);
    }

    #[test]
    fn local_offset_is_a_whole_number_of_minutes() {
        // 偏移量取自**真实当前时刻**（GetLocalTime vs GetSystemTime），
        // 与传入的 `now_ms` 无关 —— 所以这里传哪个时间都能拿到真实时区。
        let offset = local_utc_offset_minutes(1_797_566_400_000);
        assert!(offset.abs() <= 14 * 60, "时区偏移超出合理范围: {offset}");
    }
}
