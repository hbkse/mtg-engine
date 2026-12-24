use crate::ids::BARROWGOYF;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Barrowgoyf: Deathtouch, lifelink
// Barrowgoyf's power is equal to the number of card types among cards in all graveyards and its toughness is equal to that number plus 1.
// Whenever this creature deals combat damage to a player, you may mill that many cards. If you do, you may put a creature card from among them into your hand.
pub fn card() -> CardDefinition {
    let types = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::card_in_graveyard()),
        what: Aggregate::DistinctCardTypes,
    };
    CardDefinition::creature(BARROWGOYF, "Barrowgoyf", "{2}{B}", &["Lhurgoyf"], 0, 0)
        .star_pt(true, true)
        .with_keywords(&[Keyword::Deathtouch, Keyword::Lifelink])
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: types(),
                toughness: Amount::Plus(Box::new(types()), 1),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    // Rule 701.17b: not offered with fewer cards in the library.
                    Effect::Optional {
                        effect: Box::new(Effect::Mill {
                            player: PlayerRef::Controller,
                            count: Amount::EventAmount,
                        }),
                    }
                    .named("milled"),
                    // Rule 701.17c: wherever the milled cards went.
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Those(Objects::named("milled")),
                        filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ]),
            )
            .with_text("Whenever this creature deals combat damage to a player, you may mill that many cards. If you do, you may put a creature card from among them into your hand."),
        )
}
