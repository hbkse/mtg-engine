use crate::ids::WALK_IN_CLOSET_FORGOTTEN_CELLAR;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Walk-In Closet // Forgotten Cellar
// Walk-In Closet: You may play lands from your graveyard.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Forgotten Cellar: When you unlock this door, you may cast spells from your graveyard this turn, and if a card would be put into your graveyard from anywhere this turn, exile it instead.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = WALK_IN_CLOSET_FORGOTTEN_CELLAR;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Walk-In Closet", "{2}{G}")
            .with_subtypes(&["Room"])
            .with_ability(Ability::Static(StaticAbility::MayPlay {
                exiled_instead_of_graveyard: false,
                filter: ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Land),
                cast_only: false,
                free: false,
                once_per_type: false,
                condition: None,
                additional_costs: vec![],
                life_for_mana_value: false,
            })),
        CardDefinition::enchantment(id, "Forgotten Cellar", "{3}{G}{G}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![],
                    // Rules 611.2c, 614.1a: both last for the turn.
                    Effect::grant_player_abilities(vec![
                        Ability::Static(StaticAbility::MayPlay {
                            exiled_instead_of_graveyard: false,
                            filter: ObjectFilter::card_in_graveyard().you_control(),
                            cast_only: true,
                            free: false,
                            once_per_type: false,
                            condition: None,
                            additional_costs: vec![],
                            life_for_mana_value: false,
                        }),
                        Ability::Static(StaticAbility::Replace {
                            event: ProposedEvent::PutIntoGraveyard {
                                what: ObjectFilter::in_zone(FilterZone::Any)
                                    .you_own()
                                    .represented_by_card(),
                            },
                            instead: Instead::Exile,
                        }),
                    ]),
                )
                .with_text("When you unlock this door, you may cast spells from your graveyard this turn, and if a card would be put into your graveyard from anywhere this turn, exile it instead."),
            ),
    )
}
