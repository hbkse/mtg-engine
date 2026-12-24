use crate::helpers::*;
use crate::ids::TRENCHPOST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Trenchpost: {T}: Add {C}.
// {3}, {T}: Target player mills a card for each Locus you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(TRENCHPOST, "Trenchpost")
        .with_subtypes(&["Locus"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: count(ObjectFilter::permanent().subtype("Locus").you_control()),
                },
            )
            .with_text("{3}, {T}: Target player mills a card for each Locus you control."),
        )
}
