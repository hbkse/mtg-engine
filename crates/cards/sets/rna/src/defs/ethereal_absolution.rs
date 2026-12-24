use crate::helpers::*;
use crate::ids::ETHEREAL_ABSOLUTION;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Ethereal Absolution: Creatures you control get +1/+1.
// Creatures your opponents control get -1/-1.
// {2}{W}{B}: Exile target card from an opponent's graveyard. If it was a creature card, you create a 1/1 white and black Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ETHEREAL_ABSOLUTION, "Ethereal Absolution", "{4}{W}{B}")
        .with_ability(Ability::anthem(creatures_you_control(), 1, 1))
        .with_ability(Ability::anthem(opponents_creatures(), -1, -1))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}{B}")],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent),
                )],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::card_in_exile().with_type(CardType::Creature),
                        },
                        Effect::create_tokens(
                            token("rna", token_ids::SPIRIT_1_1_WHITE_BLACK),
                            1,
                        ),
                    ),
                ]),
            )
            .with_text("{2}{W}{B}: Exile target card from an opponent's graveyard. If it was a creature card, you create a 1/1 white and black Spirit creature token with flying."),
        )
}
