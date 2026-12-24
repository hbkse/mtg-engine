use crate::ids::WITHERSCALE_WURM;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Witherscale Wurm: Whenever this creature blocks or becomes blocked by a creature, that creature gains wither until end of turn.
// Whenever this creature deals damage to an opponent, remove all -1/-1 counters from it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WITHERSCALE_WURM,
        "Witherscale Wurm",
        "{4}{G}{G}",
        &["Wurm"],
        9,
        9,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                // Rules 509.3b / 509.3d.
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    blocked: None,
                },
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    by: None,
                },
            ]),
            vec![],
            Effect::gain_keyword(Objects::Triggering, Keyword::Wither),
        )
        .with_text("Whenever this creature blocks or becomes blocked by a creature, that creature gains wither until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::MinusOneMinusOne),
                },
            },
        )
        .with_text("Whenever this creature deals damage to an opponent, remove all -1/-1 counters from it."),
    )
}
