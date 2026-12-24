use crate::ids::KNOWLEDGE_POOL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Knowledge Pool: Imprint — When this artifact enters, each player exiles the top three cards of their library.
// Whenever a player casts a spell from their hand, that player exiles it. If the player does, they may cast a spell from among other cards exiled with this artifact without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KNOWLEDGE_POOL, "Knowledge Pool", "{6}")
        .with_ability(
            Ability::when_enters(Effect::ExileWithSource(Objects::TopOfLibrary {
                of: PlayerRef::EachPlayer,
                count: Box::new(Amount::Fixed(3)),
            }))
            .with_text("Imprint — When this artifact enters, each player exiles the top three cards of their library."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Any, ObjectFilter::spell().cast_from_hand()),
                vec![],
                Effect::seq(vec![
                    Effect::ExileWithSource(Objects::Triggering).named("exiled"),
                    // "If the player does": the spell was exiled.
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("exiled"),
                            filter: ObjectFilter::in_zone(FilterZone::Exile),
                        },
                        Effect::CastIfAble {
less: 0,
                            what: Objects::Matching(
                                ObjectFilter::card_in_exile()
                                    .exiled_with_source()
                                    // Rule 305.9: a land can't be cast.
                                    .not_type(CardType::Land)
                                    .other_than(Objects::Triggering),
                            ),
                            player: PlayerRef::Triggering,
                            free: true,
                            optional: true,
                            exiled_instead_of_graveyard: false,
                            cost: None,
                            any_mana: false,
                            transformed: false,
                            face_down: false,
                            spell_max_mana_value: None,
                            spells: None,
                        },
                    ),
                ]),
            )
            .with_text("Whenever a player casts a spell from their hand, that player exiles it. If the player does, they may cast a spell from among other cards exiled with this artifact without paying its mana cost."),
        )
}
