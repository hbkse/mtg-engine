use crate::helpers::*;
use crate::ids::ICHOR_DRINKER;
use mtg_engine_core::ability::{Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Ichor Drinker: Lifelink
// {B}, Exile this card from your graveyard: Incubate 2. Activate only as a sorcery. (Create an Incubator token with two +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICHOR_DRINKER,
        "Ichor Drinker",
        "{B}",
        &["Phyrexian", "Vampire"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        from_graveyard(
            vec![mana("{B}"), Cost::ExileThis],
            vec![],
            Effect::incubate(Amount::Fixed(2)),
            true,
        )
        .with_text(
            "{B}, Exile this card from your graveyard: Incubate 2. Activate only as a sorcery.",
        ),
    )
}
