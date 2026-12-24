use crate::helpers::*;
use crate::ids::CHRONOMANCER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Chronomancer: Flying
// Atomic Transmutation — {1}, {T}, Sacrifice another artifact: Draw a card.
// Unearth {2}{B} ({2}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHRONOMANCER,
        "Chronomancer",
        "{1}{B}",
        &["Necron", "Wizard"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::Tap,
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .other(),
                ),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("Atomic Transmutation — {1}, {T}, Sacrifice another artifact: Draw a card."),
    )
    .with_ability(Ability::unearth("{2}{B}"))
}
