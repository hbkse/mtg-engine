use crate::ids::KELDON_OVERSEER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Keldon Overseer: Kicker {3}{R} (You may pay an additional {3}{R} as you cast this spell.)
// Haste
// When this creature enters, if it was kicked, gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KELDON_OVERSEER,
        "Keldon Overseer",
        "{2}{R}",
        &["Human", "Warrior"],
        3,
        1,
    )
    .with_ability(Ability::kicker("{3}{R}"))
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        )
        .with_text("When this creature enters, if it was kicked, gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn."),
    )
}
