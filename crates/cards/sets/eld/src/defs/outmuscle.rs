use crate::helpers::*;
use crate::ids::OUTMUSCLE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Outmuscle: Put a +1/+1 counter on target creature you control, then it fights target creature you don't control. (Each deals damage equal to its power to the other.)
// Adamant — If at least three green mana was spent to cast this spell, the creature you control gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OUTMUSCLE, "Outmuscle", "{3}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
            // State-based actions wait until the spell has finished
            // resolving (rule 704.3), so this still saves the creature.
            Effect::when(
                adamant(ManaType::Green),
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            ),
        ]),
    )
}
