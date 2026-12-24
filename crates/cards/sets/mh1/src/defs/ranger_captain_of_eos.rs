use crate::helpers::*;
use crate::ids::RANGER_CAPTAIN_OF_EOS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ranger-Captain of Eos: When this creature enters, you may search your library for a creature card with mana value 1 or less, reveal it, put it into your hand, then shuffle.
// Sacrifice this creature: Your opponents can't cast noncreature spells this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RANGER_CAPTAIN_OF_EOS,
        "Ranger-Captain of Eos",
        "{1}{W}{W}",
        &["Human", "Soldier", "Ranger"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(may_search_to_hand(
            ObjectFilter::card_in_library()
                .with_type(CardType::Creature)
                .max_mana_value(1),
        ))
        .with_text("When this creature enters, you may search your library for a creature card with mana value 1 or less, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            // Rule 101.2: a "can't" for the rest of the turn.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::CantCast {
                spells: ObjectFilter::spell().not_type(CardType::Creature),
                casters: Who::Opponent,
            })]),
        )
        .with_text("Sacrifice this creature: Your opponents can't cast noncreature spells this turn."),
    )
}
