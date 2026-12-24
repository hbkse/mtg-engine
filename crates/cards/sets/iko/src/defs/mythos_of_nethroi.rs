use crate::helpers::*;
use crate::ids::MYTHOS_OF_NETHROI;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Mythos of Nethroi: Destroy target nonland permanent if it's a creature or if {G}{W} was spent to cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MYTHOS_OF_NETHROI, "Mythos of Nethroi", "{2}{B}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::when(
            Condition::Any(vec![
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature(),
                },
                spent_both(ManaType::Green, ManaType::White),
            ]),
            Effect::Destroy(Objects::Target(0)),
        ),
    )
}
