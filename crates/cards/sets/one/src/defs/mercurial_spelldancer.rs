use crate::helpers::*;
use crate::ids::MERCURIAL_SPELLDANCER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Mercurial Spelldancer: This creature can't be blocked.
// Whenever you cast a noncreature spell, put an oil counter on this creature.
// Whenever this creature deals combat damage to a player, you may remove two oil counters from it. If you do, when you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERCURIAL_SPELLDANCER,
        "Mercurial Spelldancer",
        "{1}{U}",
        &["Phyrexian", "Rogue"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            put_counters(Objects::This, oil(), 1),
        )
        .with_text("Whenever you cast a noncreature spell, put an oil counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            // "You may remove two oil counters": only possible with two.
            Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::RemoveCounters {
                            from: Objects::This,
                            counter: oil(),
                            count: Amount::Fixed(2),
                        },
                        // Rule 603.7b: a delayed trigger that ends with the turn.
                        Effect::Delayed {
                            at: DelayedAt::YouNextCast(instant_or_sorcery_spell()),
                            effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                            targets: vec![],
                            this_turn: true,
                        },
                    ])),
                },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may remove two oil counters from it. If you do, when you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy."),
    )
}
