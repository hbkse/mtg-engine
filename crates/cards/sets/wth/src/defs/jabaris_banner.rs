use crate::helpers::*;
use crate::ids::JABARIS_BANNER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Jabari's Banner: {1}, {T}: Target creature gains flanking until end of turn. (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JABARIS_BANNER, "Jabari's Banner", "{2}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::gain_ability(Objects::Target(0), Ability::flanking()),
        )
        .with_text("{1}, {T}: Target creature gains flanking until end of turn."),
    )
}
