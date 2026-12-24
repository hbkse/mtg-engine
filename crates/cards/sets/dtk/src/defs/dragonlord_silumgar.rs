use crate::helpers::*;
use crate::ids::DRAGONLORD_SILUMGAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dragonlord Silumgar: Flying, deathtouch
// When Dragonlord Silumgar enters, gain control of target creature or planeswalker for as long as you control Dragonlord Silumgar.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRAGONLORD_SILUMGAR, "Dragonlord Silumgar", "{4}{U}{B}", &["Elder", "Dragon"], 3, 5)
    .legendary().with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::ForAsLongAs {
                condition: ForAsLongAs::YouControlSource,
                effect: Box::new(Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                }),
            },
        )
        .with_text("When Dragonlord Silumgar enters, gain control of target creature or planeswalker for as long as you control Dragonlord Silumgar."),
    )
}
