use crate::helpers::*;
use crate::ids::EELECTROCUTE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, DamageTo, Effect};
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Eelectrocute: Eelectrocute deals 2 damage to any target.
// You may cast this card from your graveyard as long as you've rolled a 6 this turn. If you cast it this way and it would be put into your graveyard, exile it instead.
pub fn card() -> CardDefinition {
    let rolled_a_six = Condition::Happened {
        event: EventFilter::rolled_dice(Who::You)
            .with(EventPredicate::AmountAtLeast(6))
            .with(EventPredicate::AmountAtMost(6)),
        window: Window::ThisTurn,
    };
    CardDefinition::instant(EELECTROCUTE, "Eelectrocute", "{1}{R}")
        .spell(
            vec![TargetSpec::any_target()],
            Effect::damage(2, DamageTo::Target(0)),
        )
        .with_ability(Ability::CastFromGraveyardIf(rolled_a_six))
        // Rule 614.1a: only for the spell cast this way (ruling).
        .with_ability(Ability::as_long_as(
            Condition::CastByItsPermission,
            StaticAbility::Replace {
                event: ProposedEvent::PutIntoGraveyard {
                    what: ObjectFilter::spell().this(),
                },
                instead: Instead::Exile,
            },
        ))
}
