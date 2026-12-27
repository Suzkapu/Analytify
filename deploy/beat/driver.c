// Plays the graphics driver of a computer with NVIDIA graphics for a test: it knows the mode of the
// screen but refuses to wait for its beat, and it names the size of the screen in whole centimetres.
// Loaded before libdrm, see deploy/check-beat.sh.
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdlib.h>
#include <unistd.h>
#include <xf86drm.h>
#include <xf86drmMode.h>

static int number(const char *name) { const char *text = getenv(name); return text ? atoi(text) : 0; }

int drmGetDevices2(uint32_t flags, drmDevicePtr devices[], int most) {
  static char *nodes[DRM_NODE_MAX] = {"/dev/null"};
  static drmDevice device = {.nodes = nodes, .available_nodes = 1 << DRM_NODE_PRIMARY};
  if (devices && most > 0) devices[0] = &device;
  return 1;
}
void drmFreeDevices(drmDevicePtr devices[], int count) {}
void drmFreeDevice(drmDevicePtr *one) {}

static uint32_t connectors[] = {3}, crtcs[] = {1};
drmModeResPtr drmModeGetResources(int fd) {
  drmModeResPtr all = calloc(1, sizeof *all);
  all->count_connectors = 1; all->connectors = connectors;
  all->count_crtcs = 1; all->crtcs = crtcs;
  return all;
}
void drmModeFreeResources(drmModeResPtr all) { free(all); }

drmModeConnectorPtr drmModeGetConnector(int fd, uint32_t id) {
  drmModeConnectorPtr one = calloc(1, sizeof *one);
  one->connector_id = id; one->encoder_id = 2; one->connection = DRM_MODE_CONNECTED; one->count_modes = 1;
  one->mmWidth = number("SCREEN_WIDTH_MM"); one->mmHeight = number("SCREEN_HEIGHT_MM");
  return one;
}
void drmModeFreeConnector(drmModeConnectorPtr one) { free(one); }

drmModeEncoderPtr drmModeGetEncoder(int fd, uint32_t id) {
  drmModeEncoderPtr one = calloc(1, sizeof *one);
  one->encoder_id = id; one->crtc_id = 1;
  return one;
}
void drmModeFreeEncoder(drmModeEncoderPtr one) { free(one); }

drmModeCrtcPtr drmModeGetCrtc(int fd, uint32_t id) {
  drmModeCrtcPtr one = calloc(1, sizeof *one);
  one->crtc_id = id; one->mode_valid = 1;
  // 1000 x 1000 dots, so the clock in thousands is the rate.
  one->mode.clock = number("SCREEN_RATE") * 1000; one->mode.htotal = 1000; one->mode.vtotal = 1000;
  return one;
}
void drmModeFreeCrtc(drmModeCrtcPtr one) { free(one); }

// Every question for the next picture leaves one letter in the file of the test.
int drmWaitVBlank(int fd, drmVBlankPtr question) {
  const char *name = getenv("SCREEN_ASKED");
  if (name && question->request.sequence > 0) {
    int file = open(name, O_WRONLY | O_CREAT | O_APPEND, 0600);
    if (file >= 0) { if (write(file, "x", 1)) {} close(file); }
  }
  errno = EOPNOTSUPP;
  return -1;
}
