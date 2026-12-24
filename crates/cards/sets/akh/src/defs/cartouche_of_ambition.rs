use crate::helpers::*;
use crate::ids::CARTOUCHE_OF_AMBITION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Cartouche of Ambition: Enchant creature you control
// When this Aura enters, you may put a -1/-1 counter on target creature.
// Enchanted creature gets +1/+1 and has lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CARTOUCHE_OF_AMBITION,
        "Cartouche of Ambition",
        "{2}{B}",
        creatures_you_control(),
    )
    .with_subtypes(&["Aura", "Cartouche"])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(put_counters(
                    Objects::Target(0),
                    CounterKind::MinusOneMinusOne,
                    1,
                )),
            },
        )
        .with_text("When this Aura enters, you may put a -1/-1 counter on target creature."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Lifelink))
}
