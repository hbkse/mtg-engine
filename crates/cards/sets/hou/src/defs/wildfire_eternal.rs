use crate::ids::WILDFIRE_ETERNAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Afflict 4 (Whenever this creature becomes blocked, defending player loses 4 life.)
// Whenever this creature attacks and isn't blocked, you may cast an instant or sorcery spell from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDFIRE_ETERNAL,
        "Wildfire Eternal",
        "{3}{R}",
        &["Zombie", "Jackal", "Cleric"],
        1,
        4,
    )
    .with_ability(Ability::afflict(4))
    .with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![],
            // Rules 608.2g / 601.3: one choice, judged on the spell as cast.
            Effect::may_cast(Objects::Matching(ObjectFilter::card_in_hand().you_own()), true)
                .casting_spells(ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery])),
        )
        .with_text("Whenever this creature attacks and isn't blocked, you may cast an instant or sorcery spell from your hand without paying its mana cost."),
    )
}
