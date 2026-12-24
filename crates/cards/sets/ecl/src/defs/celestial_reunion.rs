use crate::ids::CELESTIAL_REUNION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Celestial Reunion: As an additional cost to cast this spell, you may choose a creature type and behold two creatures of that type.
// Search your library for a creature card with mana value X or less, reveal it, put it into your hand, then shuffle. If this spell's additional cost was paid and the revealed card is the chosen type, put that card onto the battlefield instead.
pub fn card() -> CardDefinition {
    let of_chosen_type = || ObjectFilter::in_zone(FilterZone::Any).chosen_type();
    CardDefinition::sorcery(CELESTIAL_REUNION, "Celestial Reunion", "{X}{G}")
        // Rules 118.8b / 601.2b: one optional cost, the type chosen with it.
        .with_ability(Ability::OptionalAdditionalCost(Cost::ChooseCreatureType))
        .with_ability(Ability::OptionalAdditionalCost(Cost::Behold {
            filter: of_chosen_type().with_type(CardType::Creature),
            count: 2,
            exile: false,
        }))
        .spell(
            vec![],
            Effect::seq(vec![
                // Revealed (it stays until it's put somewhere, 701.20b);
                // the library is shuffled either way.
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .max_mana_value_amount(Amount::X),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Stay,
                }
                .named("found"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("found"),
                        n: 1,
                    },
                    Effect::if_else(
                        Condition::All(vec![
                            Condition::AdditionalCostPaid,
                            Condition::Matches {
                                what: Objects::named("found"),
                                filter: of_chosen_type(),
                            },
                        ]),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("found"),
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        },
                        Effect::ReturnToHand(Objects::named("found")),
                    ),
                ),
            ]),
        )
}
