use crate::helpers::*;
use crate::ids::URSINE_MONSTROSITY;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::turn::Step;

// Ursine Monstrosity: Trample
// At the beginning of combat on your turn, mill a card and choose an opponent at random. This creature attacks that player this combat if able. Until end of turn, this creature gains indestructible and gets +1/+1 for each card type among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URSINE_MONSTROSITY,
        "Ursine Monstrosity",
        "{2}{G}",
        &["Bear", "Mutant"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                },
                // There is one opponent to choose at random. Rule 511.2:
                // "this combat".
                Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                    Objects::This,
                    Restriction::AttacksPlayerIfAble(Who::Opponent),
                ))),
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
                Effect::Pump {
                    what: Objects::This,
                    power: card_types_in_your_graveyard(),
                    toughness: card_types_in_your_graveyard(),
                },
            ]),
        )
        .with_text("At the beginning of combat on your turn, mill a card and choose an opponent at random. This creature attacks that player this combat if able. Until end of turn, this creature gains indestructible and gets +1/+1 for each card type among cards in your graveyard."),
    )
}
