use crate::helpers::*;
use crate::ids::STRAX_SONTARAN_NURSE;
use mtg_engine_core::ability::{Ability, Cost, DamageRecipient, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Strax, Sontaran Nurse: Vigilance, trample
// Grenades! — {2}, {T}, Sacrifice an artifact: Choose a player at random. When you do, Strax fights another target creature that player controls.
// Glory of Battle — Whenever Strax deals damage to a creature, put a +1/+1 counter on Strax.
pub fn card() -> CardDefinition {
    // Rule 603.12: the target is chosen once the player has been.
    let when_chosen = |theirs: ObjectFilter| {
        (
            Condition::All(vec![]),
            Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::object(theirs.other())],
                effect: Box::new(Effect::Fight {
                    a: Objects::This,
                    b: Objects::Target(0),
                }),
            },
        )
    };
    CardDefinition::creature(
        STRAX_SONTARAN_NURSE,
        "Strax, Sontaran Nurse",
        "{3}{R}{G}",
        &["Alien", "Cleric"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::Tap,
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                ),
            ],
            vec![],
            Effect::AtRandom(vec![
                when_chosen(creatures_you_control()),
                when_chosen(opponents_creatures()),
            ]),
        )
        .with_text("Grenades! — {2}, {T}, Sacrifice an artifact: Choose a player at random. When you do, Strax fights another target creature that player controls."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Creature,
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Glory of Battle — Whenever Strax deals damage to a creature, put a +1/+1 counter on Strax."),
    )
}
