use crate::ids::WAND_OF_THE_WORLDSOUL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Wand of the Worldsoul: This artifact enters tapped.
// {T}: Add {W}.
// {T}: The next spell you cast this turn has convoke.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WAND_OF_THE_WORLDSOUL, "Wand of the Worldsoul", "{2}{W}")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::NextSpellThisTurn {
                    spells: ObjectFilter::spell(),
                    ability: Box::new(Ability::Keyword(Keyword::Convoke)),
                },
            )
            .with_text("{T}: The next spell you cast this turn has convoke."),
        )
}
