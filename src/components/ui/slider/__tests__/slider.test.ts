// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { mount } from '@vue/test-utils';
import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';
import Slider from '../slider.vue';

// reka-ui's SliderThumb measures itself with a real ResizeObserver, which jsdom
// does not implement. The measurement only feeds thumb positioning, not names.
class ResizeObserverStub {
  observe() {}
  unobserve() {}
  disconnect() {}
}

function mountSlider(props: Record<string, unknown>) {
  return mount(Slider, {
    props: {
      modelValue: [10],
      min: 0,
      max: 100,
      ...props,
    },
  });
}

describe('slider thumb accessible name', () => {
  beforeEach(() => {
    vi.stubGlobal('ResizeObserver', ResizeObserverStub);
  });

  it('names the thumb through aria-labelledby when thumbLabelledby is passed', () => {
    const wrapper = mountSlider({ thumbLabelledby: 'afm-slider-label-test' });
    const thumb = wrapper.get('[role="slider"]');

    expect(thumb.attributes('aria-labelledby')).toBe('afm-slider-label-test');

    wrapper.unmount();
  });

  it('keeps thumbLabelledby off the root element', () => {
    const wrapper = mountSlider({ thumbLabelledby: 'afm-slider-label-test' });

    const rootAttributes = Array.from(wrapper.get('.sigma-ui-slider').element.attributes, attribute => attribute.name);
    expect(rootAttributes.some(name => name.toLowerCase().replace(/-/g, '').includes('thumblabelledby'))).toBe(false);

    wrapper.unmount();
  });

  it('renders no aria-labelledby when thumbLabelledby is omitted', () => {
    const wrapper = mountSlider({});

    expect(wrapper.get('[role="slider"]').attributes('aria-labelledby')).toBeUndefined();

    wrapper.unmount();
  });
});
