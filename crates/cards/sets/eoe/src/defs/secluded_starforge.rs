use crate::helpers::*;
use crate::ids::SECLUDED_STARFORGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Secluded Starforge: {T}: Add {C}.
// {2}, {T}, Tap X untapped artifacts you control: Target creature gets +X/+0 until end of turn. Activate only as a sorcery.
// {5}, {T}: Create a 2/2 colorless Robot artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::land(SECLUDED_STARFORGE, "Secluded Starforge")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    Cost::Mana(cost("{2}")),
                    Cost::Tap,
                    Cost::TapXMatching(ObjectFilter::permanent().with_type(Artifact).you_control()),
                ],
                vec![TargetSpec::creature()],
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::X,
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("{2}, {T}, Tap X untapped artifacts you control: Target creature gets +X/+0 until end of turn. Activate only as a sorcery."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(cost("{5}")), Cost::Tap],
                vec![],
                Effect::create_tokens(token("eoe", token_ids::ROBOT_2_2_COLORLESS), 1),
            )
            .with_text("{5}, {T}: Create a 2/2 colorless Robot artifact creature token."),
        )
}
