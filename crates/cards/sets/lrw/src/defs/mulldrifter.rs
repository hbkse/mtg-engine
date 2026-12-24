use crate::ids::MULLDRIFTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mulldrifter: Flying
// When this creature enters, draw two cards.
// Evoke {2}{U} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MULLDRIFTER, "Mulldrifter", "{4}{U}", &["Elemental"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::draw(2))
                .with_text("When this creature enters, draw two cards."),
        )
        .evoke("{2}{U}")
}
