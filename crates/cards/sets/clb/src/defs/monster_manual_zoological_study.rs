use crate::helpers::*;
use crate::ids::MONSTER_MANUAL_ZOOLOGICAL_STUDY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Monster Manual: {1}{G}, {T}: You may put a creature card from your hand onto the battlefield.
// // Zoological Study: Mill five cards, then return a creature card milled this way to your hand. (Then exile this card. You may cast the artifact later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MONSTER_MANUAL_ZOOLOGICAL_STUDY, "Monster Manual", "{3}{G}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}"), Cost::Tap],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text(
                "{1}{G}, {T}: You may put a creature card from your hand onto the battlefield.",
            ),
        )
        .with_adventure(
            CardDefinition::sorcery(
                MONSTER_MANUAL_ZOOLOGICAL_STUDY,
                "Zoological Study",
                "{2}{G}",
            )
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(5),
                    }
                    .named("milled"),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Those(Objects::named("milled")),
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Creature),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ]),
            ),
        )
}
