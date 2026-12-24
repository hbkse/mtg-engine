use crate::helpers::*;
use crate::ids::CROOK_OF_CONDEMNATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Crook of Condemnation: {1}, {T}: Exile target card from a graveyard.
// {1}, Exile this artifact: Exile all graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CROOK_OF_CONDEMNATION, "Crook of Condemnation", "{2}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("{1}, {T}: Exile target card from a graveyard."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::ExileThis],
                vec![],
                Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard())),
            )
            .with_text("{1}, Exile this artifact: Exile all graveyards."),
        )
}
