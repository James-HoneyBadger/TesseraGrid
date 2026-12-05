PORTNAME=	tessera-grid
DISTVERSION=	0.1.0
CATEGORIES=	science

MAINTAINER=	james@amiga-fan.net
COMMENT=	Cellular automaton simulator with graphical and headless modes
WWW=		https://github.com/James-HoneyBadger/TesseraGrid_BSD

LICENSE=	MIT
LICENSE_FILE=	${WRKSRC}/LICENSE

# x11-dl/wayland-dl/xkbcommon-dl load these at run time, so they never appear
# in the ELF NEEDED list and belong in RUN_DEPENDS.
# rfd draws its file dialogs with the XDG Desktop Portal; without the portal
# and a backend the Open/Save dialogs silently do nothing. zenity backs rfd's
# message dialogs and is the documented fallback when the portal is missing.
BUILD_DEPENDS=	rust>=1.95:lang/rust
RUN_DEPENDS=	libxkbcommon.so:x11/libxkbcommon \
		libwayland-client.so:graphics/wayland \
		xdg-desktop-portal>0:deskutils/xdg-desktop-portal \
		xdg-desktop-portal-gtk>0:x11/xdg-desktop-portal-gtk \
		zenity>0:x11/zenity

USES=		cargo desktop-file-utils gl pkgconfig xorg
USE_GITHUB=	yes
GH_ACCOUNT=	James-HoneyBadger
GH_PROJECT=	TesseraGrid_BSD
GH_TAGNAME=	127a4cb18fa063014bbccbc66f2a3c8a8b681ad5
USE_GL=		gl egl
USE_XORG=	x11 xcursor xi xrandr

CARGO_SRC_SUBDIR=	tessera-grid-rs
CARGO_BUILD=	yes
CARGO_INSTALL=	yes

PLIST_FILES=	bin/tessera \
		share/applications/tessera-grid.desktop \
		share/icons/hicolor/scalable/apps/tessera-grid.svg \
		share/metainfo/io.github.james_honeybadger.tessera-grid.metainfo.xml

post-install:
	${MKDIR} ${STAGEDIR}${PREFIX}/share/applications \
		${STAGEDIR}${PREFIX}/share/icons/hicolor/scalable/apps \
		${STAGEDIR}${PREFIX}/share/metainfo
	${INSTALL_DATA} ${WRKSRC}/packaging/arch/tessera-grid.desktop ${STAGEDIR}${PREFIX}/share/applications/
	${INSTALL_DATA} ${WRKSRC}/packaging/arch/tessera-grid.svg ${STAGEDIR}${PREFIX}/share/icons/hicolor/scalable/apps/
	${INSTALL_DATA} ${WRKSRC}/packaging/arch/tessera-grid.appdata.xml \
		${STAGEDIR}${PREFIX}/share/metainfo/io.github.james_honeybadger.tessera-grid.metainfo.xml

.include <bsd.port.mk>
