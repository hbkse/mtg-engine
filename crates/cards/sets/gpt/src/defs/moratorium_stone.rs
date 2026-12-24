use crate::helpers::*;
use crate::ids::MORATORIUM_STONE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Moratorium Stone: {2}, {T}: Exile target card from a graveyard.
// {2}{W}{B}, {T}, Sacrifice this artifact: Exile target nonland card from a graveyard, all other cards from graveyards with the same name as that card, and all permanents with that name.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MORATORIUM_STONE, "Moratorium Stone", "{1}")
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("{2}, {T}: Exile target card from a graveyard."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}{B}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().not_type(mtg_engine_core::card::CardType::Land),
                )],
                // One exile of the target, the same-named cards in graveyards
                // and the same-named permanents together.
                Effect::exile(Objects::Matching(
                    ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::in_zone(FilterZone::Any).with(Predicate::IsTarget(0)),
                        ObjectFilter::card_in_graveyard().same_name_as_target(0),
                        ObjectFilter::permanent().same_name_as_target(0),
                    ]),
                )),
            )
            .with_text("{2}{W}{B}, {T}, Sacrifice this artifact: Exile target nonland card from a graveyard, all other cards from graveyards with the same name as that card, and all permanents with that name."),
        )
}
