use crate::ids::OBEKA_BRUTE_CHRONOLOGIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Obeka, Brute Chronologist: {T}: The player whose turn it is may end the turn. (Exile all spells and abilities from the stack. The player whose turn it is discards down to their maximum hand size. Damage wears off, and "this turn" and "until end of turn" effects end.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OBEKA_BRUTE_CHRONOLOGIST,
        "Obeka, Brute Chronologist",
        "{1}{U}{B}{R}",
        &["Ogre", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::ChosenBy {
                chooser: PlayerRef::ActivePlayer,
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::EndTheTurn),
                }),
            },
        )
        .with_text("{T}: The player whose turn it is may end the turn."),
    )
}
