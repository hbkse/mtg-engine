use crate::helpers::*;
use crate::ids::LADY_OCTOPUS_INSPIRED_INVENTOR;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Lady Octopus, Inspired Inventor: Whenever you draw your first or second card each turn, put an ingenuity counter on Lady Octopus.
// {T}: You may cast an artifact spell from your hand with mana value less than or equal to the number of ingenuity counters on Lady Octopus without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LADY_OCTOPUS_INSPIRED_INVENTOR,
        "Lady Octopus, Inspired Inventor",
        "{U}",
        &["Human", "Scientist", "Villain"],
        0,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::draws(Who::You, Some(1)),
                Trigger::draws(Who::You, Some(2)),
            ]),
            vec![],
            put_counters(Objects::This, named("ingenuity"), 1),
        )
        .with_text("Whenever you draw your first or second card each turn, put an ingenuity counter on Lady Octopus."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::CastIfAble {
less: 0,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    // "An artifact spell ... with mana value ...": the spell
                    // as cast (601.3, 716.3), not the card.
                    spell_max_mana_value: None,
                    spells: Some(ObjectFilter::spell().with_type(Artifact).max_mana_value_amount(
                        Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("ingenuity")),
                        },
                    )),
                    what: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                },
            ]),
        )
        .with_text("{T}: You may cast an artifact spell from your hand with mana value less than or equal to the number of ingenuity counters on Lady Octopus without paying its mana cost."),
    )
}
