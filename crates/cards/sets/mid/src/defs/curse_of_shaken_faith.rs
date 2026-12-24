use crate::ids::CURSE_OF_SHAKEN_FAITH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Curse of Shaken Faith: Enchant player
// Whenever enchanted player casts a spell other than the first spell they cast each turn or copies a spell, this Aura deals 2 damage to them.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_SHAKEN_FAITH,
        "Curse of Shaken Faith",
        "{1}{R}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::On(
                    EventFilter::new(EventKind::SpellCast)
                        .with(EventPredicate::PlayerIs(PlayerRef::EnchantedPlayer))
                        .object(ObjectFilter::spell().nth_or_later_spell_this_turn(2)),
                ),
                Trigger::On(
                    EventFilter::new(EventKind::SpellCopied)
                        .with(EventPredicate::PlayerIs(PlayerRef::EnchantedPlayer)),
                ),
            ]),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EnchantedPlayer),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever enchanted player casts a spell other than the first spell they cast each turn or copies a spell, this Aura deals 2 damage to them."),
    )
}
