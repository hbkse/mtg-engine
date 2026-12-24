use crate::helpers::*;
use crate::ids::CANOPTEK_WRAITH;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Canoptek Wraith: Wraith Form — This creature can't be blocked.
// Transdimensional Scout — When this creature deals combat damage to a player, you may pay {3} and sacrifice it. If you do, choose a land you control. Then search your library for up to two basic land cards which have the same name as the chosen land, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CANOPTEK_WRAITH, "Canoptek Wraith", "{3}", &["Wraith"], 2, 1)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::ManaAndSacrifice {
                        mana: cost("{3}"),
                        filter: ObjectFilter::attached_self(),
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            ObjectFilter::permanent()
                                .with_type(CardType::Land)
                                .you_control(),
                            1,
                        )
                        .named("chosen"),
                        Effect::search_library(
                            ObjectFilter::basic_land_card_in_library()
                                .same_name_as(Objects::named("chosen")),
                            2,
                            CardDestination::BattlefieldTapped,
                        ),
                    ]))),
                    otherwise: None,
                },
            )
            .with_text("Transdimensional Scout — When this creature deals combat damage to a player, you may pay {3} and sacrifice it. If you do, choose a land you control. Then search your library for up to two basic land cards which have the same name as the chosen land, put them onto the battlefield tapped, then shuffle."),
        )
}
