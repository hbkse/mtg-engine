use crate::helpers::*;
use crate::ids::GREENHOUSE_RICKETY_GAZEBO;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Greenhouse // Rickety Gazebo
// Greenhouse: Lands you control have "{T}: Add one mana of any color."
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Rickety Gazebo: When you unlock this door, mill four cards, then return up to two permanent cards from among them to your hand.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = GREENHOUSE_RICKETY_GAZEBO;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Greenhouse", "{2}{G}")
            .with_subtypes(&["Room"])
            .with_ability(Ability::Static(StaticAbility::GrantAbility {
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
                ability: Box::new(Ability::tap_for_mana_of_choice(&all_colors())),
            })),
        CardDefinition::enchantment(id, "Rickety Gazebo", "{3}{G}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![],
                    Effect::seq(vec![
                        Effect::Mill {
                            player: PlayerRef::Controller,
                            count: Amount::Fixed(4),
                        }.named("milled"),
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::Those(Objects::named("milled")),
                            filter: permanent_card(FilterZone::Any),
                            min: 0,
                            max: 2,
                            destination: CardDestination::Hand,
                            rest: RestDestination::Stay,
                            together: vec![],
                        },
                    ]),
                )
                .with_text("When you unlock this door, mill four cards, then return up to two permanent cards from among them to your hand."),
            ),
    )
}
