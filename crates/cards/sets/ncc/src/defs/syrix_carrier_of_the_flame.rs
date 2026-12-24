use crate::helpers::*;
use crate::ids::SYRIX_CARRIER_OF_THE_FLAME;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Syrix, Carrier of the Flame: Flying, haste
// At the beginning of each end step, if a creature card left your graveyard this turn, target Phoenix you control deals damage equal to its power to any target.
// Whenever another Phoenix you control dies, you may cast this card from your graveyard.
pub fn card() -> CardDefinition {
    let phoenix = || ObjectFilter::permanent().subtype("Phoenix").you_control();
    CardDefinition::creature(SYRIX_CARRIER_OF_THE_FLAME, "Syrix, Carrier of the Flame", "{2}{B}{R}", &["Phoenix"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Flying, Keyword::Haste])
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::happened_this_turn(
                    EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .you_own()
                                .with_type(CardType::Creature),
                        ),
                ),
                vec![TargetSpec::object(phoenix()), TargetSpec::any_target()],
                deals_its(Objects::Target(0), DamageTo::Target(1), Quantity::Power),
            )
            .with_text("At the beginning of each end step, if a creature card left your graveyard this turn, target Phoenix you control deals damage equal to its power to any target."),
        )
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::dies(phoenix().other()),
                None,
                vec![],
                // Ruling: cast as the ability resolves, or not at all; only
                // from the graveyard.
                Effect::may_cast(
                    Objects::Matching(ObjectFilter::card_in_graveyard().this()),
                    false,
                ),
            )
            .with_text("Whenever another Phoenix you control dies, you may cast this card from your graveyard."),
        )
}
