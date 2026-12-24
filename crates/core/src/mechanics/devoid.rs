//! Devoid (rule 702.114): `Keyword::Devoid` and the builder
//! `CardDefinition::devoid`, which gives the card the keyword and no
//! colors. Devoid is a characteristic-defining ability (604.3) that
//! functions everywhere, even outside the game (702.114a), so the
//! definition itself is colorless: in every zone, layer 5 starts from no
//! color and other color-changing effects apply after it (613.3). An
//! object that loses devoid stays colorless (its rulings: the color is
//! set before abilities are lost).

use crate::ability::Keyword;
use crate::card::CardDefinition;

impl CardDefinition {
    /// Devoid (rule 702.114a): "This object is colorless." Clears the
    /// colors the mana cost gave the card (105.2) and adds the keyword.
    pub fn devoid(mut self) -> Self {
        self.colors.clear();
        self.with_keywords(&[Keyword::Devoid])
    }
}
