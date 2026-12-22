// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// FORK-MODIFICATION 2026-12-22（批次 110）：「位置 / 此电脑」虚拟页的地址
// 从自定义地址名 `shell:MyComputerFolder` 换成 Windows 自带的 shell 命名空间节点
// `shell:MyComputerFolder`。
//
// 为什么换：`sfm:` 是应用私有的地址名，Windows 与外部工具都不认识；
// `shell:MyComputerFolder` 是 Windows 资源管理器「此电脑」的正式写法，
// 复制到别处、粘贴给外部工具都能对上。
//
// 本模块**零依赖** —— `shell-paths.ts` 要 import 这里的判定，
// 任何反向 import 都会形成循环。

export const LOCATIONS_VIRTUAL_PATH = 'shell:MyComputerFolder';
export const WSL_HOST_VIRTUAL_PATH = '//wsl.localhost';

/**
 * 这条路径是不是「位置 / 此电脑」虚拟页。
 *
 * 口径：trim → 反斜杠转正斜杠 → 去尾斜杠 → 小写比较。
 */
export function isVirtualLocationPath(path: string): boolean {
  const normalizedPath = path.trim().replace(/\\/g, '/').replace(/\/+$/, '').toLowerCase();

  return normalizedPath === LOCATIONS_VIRTUAL_PATH.toLowerCase();
}

export function isWslHostVirtualPath(path: string): boolean {
  const normalizedPath = path.replace(/\\/g, '/').replace(/\/+$/, '').toLowerCase();

  return normalizedPath === WSL_HOST_VIRTUAL_PATH || normalizedPath === '//wsl$';
}

export function isVirtualDirectoryPath(path: string): boolean {
  return isVirtualLocationPath(path) || isWslHostVirtualPath(path);
}
