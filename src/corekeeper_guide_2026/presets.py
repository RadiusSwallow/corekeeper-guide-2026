"""Named sample presets. Values are examples for the write-up."""

PRESETS = {
    'Boss Checklist': 'Sample note for Boss Checklist on Core Keeper.',
    'Crop Planner': 'Sample note for Crop Planner on Core Keeper.',
    'Ore Scanner': 'Sample note for Ore Scanner on Core Keeper.',
}


def names():
    return list(PRESETS)


def get(name):
    return PRESETS[name]
