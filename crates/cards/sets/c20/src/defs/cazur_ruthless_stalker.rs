use crate::helpers::*;
use crate::ids::CAZUR_RUTHLESS_STALKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Cazur, Ruthless Stalker: Partner with Ukkima, Stalking Shadow (When this creature enters, target player may put Ukkima into their hand from their library, then shuffle.)
// Whenever a creature you control deals combat damage to a player, put a +1/+1 counter on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAZUR_RUTHLESS_STALKER,
        "Cazur, Ruthless Stalker",
        "{3}{G}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .legendary()
    .partner_with("Ukkima, Stalking Shadow")
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            plus_one_counter(Objects::Triggering),
        )
        .with_text("Whenever a creature you control deals combat damage to a player, put a +1/+1 counter on that creature."),
    )
}
