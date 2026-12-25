export function loadImageFromFilePath(imagePath: string): Promise<HTMLImageElement> {
  return new Promise<HTMLImageElement>((resolve, reject) => {
    const image = new Image();
    image.addEventListener('load', () => resolve(image));
    image.addEventListener('error', reject);

    if (
      imagePath.startsWith('data:')
      || imagePath.startsWith('blob:')
      || imagePath.startsWith('asset:')
      || imagePath.startsWith('http://')
      || imagePath.startsWith('https://')
    ) {
      image.src = imagePath;
      return;
    }

    const src = imagePath.startsWith('file://') ? imagePath : `file://${imagePath}`;
    image.src = src.includes('?') ? src : `${src}?timestamp=${Date.now()}`;
  });
}
