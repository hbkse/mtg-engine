use crate::helpers::*;
use crate::ids::INFERNAL_IDOL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Infernal Idol: {T}: Add {B}.
// {1}{B}{B}, {T}, Sacrifice this artifact: You draw two cards and lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(INFERNAL_IDOL, "Infernal Idol", "{3}")
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}{B}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![Effect::draw(2), lose(2, PlayerRef::Controller)]),
            )
            .with_text(
                "{1}{B}{B}, {T}, Sacrifice this artifact: You draw two cards and lose 2 life.",
            ),
        )
}
