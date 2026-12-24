use crate::helpers::*;
use crate::ids::BRAMBLE_FAMILIAR_FETCH_QUEST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Bramble Familiar: {T}: Add {G}.
// {1}{G}, {T}, Discard a card: Return this creature to its owner's hand.
// // Fetch Quest: Mill seven cards. Then put a creature, enchantment, or land card from among the milled cards onto the battlefield. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAMBLE_FAMILIAR_FETCH_QUEST,
        "Bramble Familiar",
        "{1}{G}",
        &["Elemental", "Raccoon"],
        2,
        2,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{1}{G}, {T}, Discard a card: Return this creature to its owner's hand."),
    )
    .with_adventure(
        CardDefinition::sorcery(BRAMBLE_FAMILIAR_FETCH_QUEST, "Fetch Quest", "{5}{G}{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(7),
                    }
                    .named("milled"),
                    // Rule 701.17a: the milled cards are the ones just moved.
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Those(Objects::named("milled")),
                        filter: ObjectFilter::in_zone(FilterZone::Any).any_type(&[
                            CardType::Creature,
                            CardType::Enchantment,
                            CardType::Land,
                        ]),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ]),
            ),
    )
}
