use crate::ids::EMBERWILDE_CALIPH;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Emberwilde Caliph: Flying, trample
// This creature attacks each combat if able.
// Whenever this creature deals damage, you lose that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMBERWILDE_CALIPH,
        "Emberwilde Caliph",
        "{2}{U}{R}",
        &["Djinn"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage_at_least(ObjectFilter::attached_self(), 1),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature deals damage, you lose that much life."),
    )
}
