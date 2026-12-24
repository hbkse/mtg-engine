use crate::helpers::*;
use crate::ids::JETS_BRAINWASHING;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Jet's Brainwashing: Kicker {3} (You may pay an additional {3} as you cast this spell.)
// Target creature can't block this turn. If this spell was kicked, gain control of that creature until end of turn, untap it, and it gains haste until end of turn.
// Create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(JETS_BRAINWASHING, "Jet's Brainwashing", "{R}")
        .with_ability(Ability::kicker("{3}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::restrict(Objects::Target(0), Restriction::CantBlock),
                Effect::when(
                    Condition::Kicked,
                    Effect::seq(vec![
                        Effect::GainControl {
                            what: Objects::Target(0),
                            player: PlayerRef::Controller,
                            until_end_of_turn: true,
                        },
                        Effect::Untap(Objects::Target(0)),
                        Effect::gain_keyword(Objects::Target(0), Haste),
                    ]),
                ),
                create_clue(),
            ]),
        )
}
