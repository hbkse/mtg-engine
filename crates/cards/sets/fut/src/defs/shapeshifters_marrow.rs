use crate::ids::SHAPESHIFTERS_MARROW;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Shapeshifter's Marrow: At the beginning of each opponent's upkeep, that player reveals the top card of their library. If it's a creature card, the player puts the card into their graveyard and this enchantment becomes a copy of that card. (If it does, it loses this ability.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SHAPESHIFTERS_MARROW, "Shapeshifter's Marrow", "{2}{U}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Opponent),
                vec![],
                Effect::seq(vec![
                    Effect::RevealUntil {
                        player: PlayerRef::Triggering,
                        filter: ObjectFilter::card_in_library(),
                        destination: CardDestination::Stay,
                        rest: RestDestination::Stay,
                        count: Some(mtg_engine_core::effect::Amount::Fixed(1)),
                        choose: None,
                    }.named("revealed"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("revealed"),
                            filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                        },
                        Effect::seq(vec![
                            Effect::PutIntoGraveyard(Objects::named("revealed")).named("put away"),
                            // The card as the graveyard now holds it; the copy
                            // loses this ability (rule 707.2).
                            Effect::BecomeCopy {
                                what: Objects::This,
                                of: Objects::named("put away"),
                                except: CopyExceptions::default(),
                                keep_this_ability: false,
                                until_end_of_turn: false,
                            },
                        ]),
                    ),
                ]),
            )
            .with_text("At the beginning of each opponent's upkeep, that player reveals the top card of their library. If it's a creature card, the player puts the card into their graveyard and this enchantment becomes a copy of that card."),
        )
}
