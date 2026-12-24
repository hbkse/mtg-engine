use crate::helpers::*;
use crate::ids::NAYA_SOJOURNERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Naya Sojourners: When you cycle this card and when this creature dies, you may put a +1/+1 counter on target creature.
// Cycling {2}{G} ({2}{G}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(NAYA_SOJOURNERS, "Naya Sojourners", "{2}{R}{G}{W}", &["Elf", "Shaman"], 5, 3)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::CycleThis,
                    Trigger::dies(ObjectFilter::attached_self()),
                ]),
                vec![TargetSpec::creature()],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1)),
                },
            )
            .with_text("When you cycle this card and when this creature dies, you may put a +1/+1 counter on target creature."),
        )
        .with_ability(Ability::cycling("{2}{G}"))
}
