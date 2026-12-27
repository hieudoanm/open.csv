import '@testing-library/jest-dom/vitest';
import { configure } from '@testing-library/react';
import { TextDecoder, TextEncoder } from 'node:util';
import { vi } from 'vitest';

global.TextEncoder = TextEncoder as unknown as typeof global.TextEncoder;
global.TextDecoder = TextDecoder as unknown as typeof global.TextDecoder;

if (typeof Element !== 'undefined') {
  Element.prototype.scrollIntoView = () => {};
  Element.prototype.scrollTo = () => {};
  Element.prototype.setPointerCapture = () => {};
  Element.prototype.releasePointerCapture = () => {};
}

global.requestAnimationFrame = (cb: FrameRequestCallback): number =>
  setTimeout(() => cb(Date.now()), 0) as unknown as number;
global.cancelAnimationFrame = (id: number): void =>
  clearTimeout(id as unknown as NodeJS.Timeout);

class MockObserver {
  observe() {}
  unobserve() {}
  disconnect() {}
}

global.ResizeObserver = MockObserver as unknown as typeof ResizeObserver;
global.IntersectionObserver = MockObserver as unknown as typeof IntersectionObserver;

const installDomMocks = (): void => {
  Object.defineProperty(window, 'matchMedia', {
    configurable: true,
    writable: true,
    value: vi.fn().mockImplementation((query: string) => ({
      matches: false,
      media: query,
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
      addListener: vi.fn(),
      removeListener: vi.fn(),
      dispatchEvent: vi.fn(),
    })),
  });

  Object.defineProperty(window, 'alert', {
    configurable: true,
    writable: true,
    value: vi.fn(),
  });
  Object.defineProperty(window, 'confirm', {
    configurable: true,
    writable: true,
    value: vi.fn(() => true),
  });

  Object.defineProperty(URL, 'createObjectURL', {
    configurable: true,
    writable: true,
    value: vi.fn(() => 'blob:test'),
  });
  Object.defineProperty(URL, 'revokeObjectURL', {
    configurable: true,
    writable: true,
    value: vi.fn(),
  });
};

if (typeof window !== 'undefined') {
  installDomMocks();
}

configure({ asyncUtilTimeout: 5000 });

// @testing-library/dom detects fake timers through the `jest` global and
// calls `jest.advanceTimersByTime` inside waitFor — bridge it to vitest.
(globalThis as Record<string, unknown>).jest = {
  advanceTimersByTime: (ms: number) => vi.advanceTimersByTime(ms),
};
