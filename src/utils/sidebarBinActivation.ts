export function activateSidebarBin(
  id: number,
  activeDragBinId: number | null,
  consumeDragClick: () => boolean,
  onSelect: (id: number) => void,
) {
  if (!consumeDragClick() && activeDragBinId === null) onSelect(id);
}
