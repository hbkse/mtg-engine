use crate::helpers::*;
use crate::ids::GOBLIN_RIMERUNNER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Goblin Rimerunner: {T}: Target creature can't block this turn.
// {S}: This creature gains haste until end of turn. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_RIMERUNNER,
        "Goblin Rimerunner",
        "{2}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    .with_supertype(Supertype::Snow)
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("{T}: Target creature can't block this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{S}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Haste),
        )
        .with_text("{S}: This creature gains haste until end of turn."),
    )
}
