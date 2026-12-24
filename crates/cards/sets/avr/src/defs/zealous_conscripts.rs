use crate::ids::ZEALOUS_CONSCRIPTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Zealous Conscripts: Haste
// When this creature enters, gain control of target permanent until end of turn. Untap that permanent. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZEALOUS_CONSCRIPTS, "Zealous Conscripts", "{4}{R}", &["Human", "Warrior"], 3, 3)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::permanent()],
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
            .with_text("When this creature enters, gain control of target permanent until end of turn. Untap that permanent. It gains haste until end of turn."),
        )
}
