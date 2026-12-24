use crate::ids::SOUL_OF_ETERNITY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, PlayerRef};

// Soul of Eternity: Soul of Eternity's power and toughness are each equal to your life total.
// Encore {7}{W}{W} ({7}{W}{W}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOUL_OF_ETERNITY,
        "Soul of Eternity",
        "{5}{W}{W}",
        &["Avatar"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::LifeOf(PlayerRef::Controller),
            toughness: Amount::LifeOf(PlayerRef::Controller),
        },
    ))
    .with_ability(Ability::encore("{7}{W}{W}"))
}
