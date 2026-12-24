use crate::helpers::*;
use crate::ids::BEYEEN_VEIL_BEYEEN_COAST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaType;

// Beyeen Veil: Creatures your opponents control get -2/-0 until end of turn.
// // Beyeen Coast: This land enters tapped.
// {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BEYEEN_VEIL_BEYEEN_COAST, "Beyeen Veil", "{1}{U}")
        .spell(
            vec![],
            Effect::Pump {
                what: Objects::Matching(opponents_creatures()),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(0),
            },
        )
        .with_modal_back_face(
            CardDefinition::land(BEYEEN_VEIL_BEYEEN_COAST, "Beyeen Coast")
                .with_ability(Ability::enters_tapped())
                .with_ability(Ability::tap_for_mana(ManaType::Blue)),
        )
}
