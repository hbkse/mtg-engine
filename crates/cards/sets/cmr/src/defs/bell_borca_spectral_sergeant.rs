use crate::helpers::*;
use crate::ids::BELL_BORCA_SPECTRAL_SERGEANT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, PlayUntil};

// Bell Borca, Spectral Sergeant: Note the mana value of each card as it's put into exile.
// Bell Borca's power is equal to the greatest number noted for it this turn.
// At the beginning of your upkeep, exile the top card of your library. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELL_BORCA_SPECTRAL_SERGEANT,
        "Bell Borca, Spectral Sergeant",
        "{2}{R}{W}",
        &["Spirit", "Soldier"],
        0,
        5,
    )
    .legendary()
    .star_pt(true, false)
    .with_ability(Ability::Static(StaticAbility::NotesManaValuesOfExiledCards))
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::GreatestNotedThisTurn,
            toughness: Amount::Fixed(5),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("At the beginning of your upkeep, exile the top card of your library. You may play that card this turn."),
    )
}
