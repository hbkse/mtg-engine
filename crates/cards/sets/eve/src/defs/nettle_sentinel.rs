use crate::ids::NETTLE_SENTINEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Nettle Sentinel: This creature doesn't untap during your untap step.
// Whenever you cast a green spell, you may untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NETTLE_SENTINEL,
        "Nettle Sentinel",
        "{G}",
        &["Elf", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::Green)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Untap(Objects::This)),
            },
        )
        .with_text("Whenever you cast a green spell, you may untap this creature."),
    )
}
