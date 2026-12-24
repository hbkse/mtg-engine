use crate::helpers::*;
use crate::ids::CAVE_PEOPLE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Cave People: Whenever this creature attacks, it gets +1/-2 until end of turn.
// {1}{R}{R}, {T}: Target creature gains mountainwalk until end of turn. (It can't be blocked as long as defending player controls a Mountain.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CAVE_PEOPLE, "Cave People", "{1}{R}{R}", &["Human"], 1, 4)
        .with_ability(
            Ability::when_attacks(Effect::pump_self(1, -2))
                .with_text("Whenever this creature attacks, it gets +1/-2 until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}{R}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Mountainwalk),
            )
            .with_text("{1}{R}{R}, {T}: Target creature gains mountainwalk until end of turn."),
        )
}
