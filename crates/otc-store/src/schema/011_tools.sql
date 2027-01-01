-- What the owner of an engineering computer lets OTCenter start there: names and purposes as JSON.
ALTER TABLE bridge ADD COLUMN tools TEXT NOT NULL DEFAULT '[]';
-- The program that turns the files of this folder into open formats. Empty for none.
ALTER TABLE watch ADD COLUMN tool TEXT NOT NULL DEFAULT '';
-- What the device told about its program on the day this version was read, as JSON. After a restore
-- it has to tell the same.
ALTER TABLE version ADD COLUMN fingerprint TEXT;
-- What sort of file an image is: only 'raw' can be written to a card.
ALTER TABLE card_image ADD COLUMN kind TEXT NOT NULL DEFAULT 'raw';
-- The program and the computer that made it for OTCenter. Empty for every other image.
ALTER TABLE card_image ADD COLUMN program TEXT NOT NULL DEFAULT '';
