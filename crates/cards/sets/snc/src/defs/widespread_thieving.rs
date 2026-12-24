use crate::helpers::*;
use crate::ids::WIDESPREAD_THIEVING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Widespread Thieving: Hideaway 5 (When this enchantment enters, look at the top five cards of your library, exile one face down, then put the rest on the bottom in a random order.)
// Whenever you cast a multicolored spell, create a Treasure token. Then you may pay {W}{U}{B}{R}{G}. If you do, you may play the exiled card without paying its mana cost.
pub fn card() -> CardDefinition {
    let exiled = || Objects::ExiledWithThis;
    CardDefinition::enchantment(WIDESPREAD_THIEVING, "Widespread Thieving", "{2}{R}")
        .with_ability(Ability::hideaway(5))
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().multicolored()),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("snc", token_ids::TREASURE), 1),
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Mana {
                            mana: cost("{W}{U}{B}{R}{G}"),
                            life: 0,
                        },
                        // Rules 406.3a / 305.9: a land is played as the land
                        // play (if able), anything else cast.
                        then: Some(Box::new(Effect::if_else(
                            Condition::Matches {
                                what: exiled(),
                                filter: ObjectFilter::in_zone(FilterZone::Exile)
                                    .with(Predicate::TypeFaceUp(vec![CardType::Land])),
                            },
                            Effect::Optional {
                                effect: Box::new(Effect::PlayLand(exiled())),
                            },
                            Effect::CastIfAble {
less: 0,
                                any_mana: false,
                                transformed: false,
                                face_down: false,
                                spell_max_mana_value: None,
                                spells: None,
                                what: exiled(),
                                player: PlayerRef::Controller,
                                free: true,
                                optional: true,
                                exiled_instead_of_graveyard: false,
                                cost: None,
                            },
                        ))),
                        otherwise: None,
                    },
                ]),
            )
            .with_text("Whenever you cast a multicolored spell, create a Treasure token. Then you may pay {W}{U}{B}{R}{G}. If you do, you may play the exiled card without paying its mana cost."),
        )
}
