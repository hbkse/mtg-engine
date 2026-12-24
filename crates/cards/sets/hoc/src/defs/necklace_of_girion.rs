use crate::helpers::*;
use crate::ids::NECKLACE_OF_GIRION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Necklace of Girion: Whenever you cast a green spell and whenever a Forest you control enters, put a +1/+1 counter on target creature you control.
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NECKLACE_OF_GIRION, "Necklace of Girion", "{2}{G}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::you_cast(ObjectFilter::spell().color(Color::Green)),
                    Trigger::enters(ObjectFilter::permanent().subtype("Forest").you_control()),
                ]),
                vec![TargetSpec::creature().you_control()],
                plus_one_counter(Objects::Target(0)),
            )
            .with_text("Whenever you cast a green spell and whenever a Forest you control enters, put a +1/+1 counter on target creature you control."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Green))
}
