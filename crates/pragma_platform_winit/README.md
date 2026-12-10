# pragma_platform_winit

The winit backend of the [pragma platform layer](https://github.com/razedproduction/pragma.component-platform):
`WinitPlatform` implements `PlatformBackend` over winit (Win32 on Windows, Wayland and X11 on
Linux), with no winit type in its API. Use it through the `pragma_platform` facade
(`pragma_platform::Platform`).

License: MIT.
