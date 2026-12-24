use crate::ids::INVENTORS_GOGGLES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Inventor's Goggles: Equipped creature gets +1/+2.
// Whenever an Artificer you control enters, you may attach this Equipment to it.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(INVENTORS_GOGGLES, "Inventor's Goggles", "{1}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().subtype("Artificer").you_control()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Attach {
                        what: Objects::This,
                        to: Objects::Triggering,
                    }),
                },
            )
            .with_text(
                "Whenever an Artificer you control enters, you may attach this Equipment to it.",
            ),
        )
}
