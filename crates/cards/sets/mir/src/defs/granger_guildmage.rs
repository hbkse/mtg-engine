use crate::helpers::*;
use crate::ids::GRANGER_GUILDMAGE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Granger Guildmage: {R}, {T}: This creature deals 1 damage to any target and 1 damage to you.
// {W}, {T}: Target creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRANGER_GUILDMAGE,
        "Granger Guildmage",
        "{G}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::Fixed(1)),
                    (DamageTo::Players(PlayerRef::Controller), Amount::Fixed(1)),
                ],
            ),
        )
        .with_text("{R}, {T}: This creature deals 1 damage to any target and 1 damage to you."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        )
        .with_text("{W}, {T}: Target creature gains first strike until end of turn."),
    )
}
