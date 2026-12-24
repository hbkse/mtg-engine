use crate::ids::HALVAR_GOD_OF_BATTLE_SWORD_OF_THE_REALMS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Halvar, God of Battle: Creatures you control that are enchanted or equipped have double strike.
// At the beginning of each combat, you may attach target Aura or Equipment attached to a creature you control to target creature you control.
// // Sword of the Realms: Equipped creature gets +2/+0 and has vigilance.
// Whenever equipped creature dies, return it to its owner's hand.
// Equip {1}{W}
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    let creatures = || ObjectFilter::creature().you_control();
    CardDefinition::creature(
        HALVAR_GOD_OF_BATTLE_SWORD_OF_THE_REALMS,
        "Halvar, God of Battle",
        "{2}{W}{W}",
        &["God"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::grant(
        creatures().any_of(vec![any().enchanted(true), any().equipped(true)]),
        DoubleStrike,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
            vec![
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .any_of(vec![any().subtype("Aura"), any().subtype("Equipment")])
                        .attached_to(creatures()),
                ),
                TargetSpec::object(creatures()).separate_word(),
            ],
            Effect::Optional {
                effect: Box::new(Effect::Attach {
                    what: Objects::Target(0),
                    to: Objects::Target(1),
                }),
            },
        )
        .with_text("At the beginning of each combat, you may attach target Aura or Equipment attached to a creature you control to target creature you control."),
    )
    .with_modal_back_face(
        CardDefinition::equipment(
            HALVAR_GOD_OF_BATTLE_SWORD_OF_THE_REALMS,
            "Sword of the Realms",
            "{1}{W}",
            "{1}{W}",
        )
        .legendary()
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![],
                Effect::ReturnToHand(Objects::Triggering),
            )
            .with_text("Whenever equipped creature dies, return it to its owner's hand."),
        ),
    )
}
