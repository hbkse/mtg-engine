use crate::ids::SILENT_HALLCREEPER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Silent Hallcreeper: This creature can't be blocked.
// Whenever this creature deals combat damage to a player, choose one that hasn't been chosen —
// • Put two +1/+1 counters on this creature.
// • Draw a card.
// • This creature becomes a copy of another target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILENT_HALLCREEPER,
        "Silent Hallcreeper",
        "{1}{U}",
        &["Horror"],
        1,
        1,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_deals_combat_damage_to_player(),
            None,
            vec![
                (
                    vec![],
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(2),
                    },
                ),
                (vec![], Effect::draw(1)),
                (
                    vec![TargetSpec::creature().you_control().other()],
                    // Rule 707.9: it has no exceptions and no duration.
                    Effect::BecomeCopy {
                        what: Objects::This,
                        of: Objects::Target(0),
                        except: CopyExceptions::default(),
                        keep_this_ability: false,
                        until_end_of_turn: false,
                    },
                ),
            ],
            true,
        )
        .with_text("Whenever this creature deals combat damage to a player, choose one that hasn't been chosen —"),
    )
}
