use crate::helpers::*;
use crate::ids::GAEAS_TOUCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, ManaProduce, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Gaea's Touch: {0}: You may put a basic Forest card from your hand onto the battlefield. Activate only as a sorcery and only once each turn.
// Sacrifice this enchantment: Add {G}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GAEAS_TOUCH, "Gaea's Touch", "{G}{G}")
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{0}")],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand()
                        .with_type(CardType::Land)
                        .supertype(Supertype::Basic)
                        .subtype("Forest"),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .activate_only_once_each_turn()
            .with_text("{0}: You may put a basic Forest card from your hand onto the battlefield. Activate only as a sorcery and only once each turn."),
        )
        .with_ability(mana_ability(
            vec![Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green; 2])),
        ))
}
