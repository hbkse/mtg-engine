use crate::helpers::*;
use crate::ids::NEW_BLOOD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// New Blood: As an additional cost to cast this spell, tap an untapped Vampire you control.
// Gain control of target creature. Change the text of that creature by replacing all instances of one creature type with Vampire.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NEW_BLOOD, "New Blood", "{2}{B}{B}")
        .with_ability(Ability::AdditionalCost(Cost::tap_matching(
            ObjectFilter::permanent()
                .subtype("Vampire")
                .you_control()
                .tapped(false),
            1,
        )))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
                // Rules 612.1 / 612.2a.
                Effect::change_creature_type_text_to(Objects::Target(0), "Vampire"),
            ]),
        )
}
