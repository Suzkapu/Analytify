# Install Analytify

Every version so far is a preview. You find all files under [Releases](https://github.com/Suzkapu/Analytify/releases). Open the newest version at the top and look below **Assets**.

## Browser

Open [analytify.dynv6.net](https://analytify.dynv6.net). There is nothing to install. Use this on an iPhone, iPad or Mac too.

## Android

1. Download the file that ends in `android-aarch64.apk`.
2. Open it. Android may ask whether your browser is allowed to install apps. Allow it for this step.

The app does not update itself. To get updates, add `https://github.com/Suzkapu/Analytify` to the app [Obtainium](https://github.com/ImranR98/Obtainium) and switch on **Include prereleases**.

## Windows

1. Download the file that ends in `windows-x86_64-setup.exe`.
2. Open it. Windows warns about an unknown publisher, because the installer is not signed. Choose **More info** and then **Run anyway**.

To update, download the newest file and install it the same way.

## Linux

- **Any distribution:** download the file that ends in `linux-x86_64.AppImage`, or `linux-aarch64.AppImage` for a computer with an ARM64 processor, allow it to run in its properties and open it.
- **Debian and Ubuntu:** download the file that ends in `linux-amd64.deb`, or `linux-arm64.deb` for an ARM64 processor, and open it with your software centre.

The app draws with the graphics card. If its window stays empty or closes at once, start it with `WEBKIT_DISABLE_DMABUF_RENDERER=1` in front of its name in a terminal. It then draws without the graphics card, which is slower but works everywhere.

To update, download the newest file again.

## Connect Spotify

You can look around with invented music first. Choose **Try it with sample data**.

For your own music you need Spotify Premium and your own app entry in the [Spotify dashboard](https://developer.spotify.com/dashboard). Choose **Connect Spotify** in Analytify. It shows the address you have to enter there and where to paste the client ID. Never enter the client secret anywhere.
