use crate::helpers::*;
use crate::ids::SAY_ITS_NAME;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Say Its Name: Mill three cards. Then you may return a creature or land card from your graveyard to your hand.
// Exile this card and two other cards named Say Its Name from your graveyard: Search your graveyard, hand, and/or library for a card named Altanak, the Thrice-Called and put it onto the battlefield. If you search your library this way, shuffle. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SAY_ITS_NAME, "Say Its Name", "{1}{G}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .with_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_ability(
            // Rules 118.3 / 602.2b: this card and exactly two other cards
            // with its name. Rules 608.2d, 701.23a: any of the three zones;
            // only a library searched is shuffled.
            from_graveyard(
                vec![
                    Cost::ExileThis,
                    Cost::exile_cards(
                        ObjectFilter::card_in_graveyard()
                            .you_own()
                            .named("Say Its Name")
                            .other(),
                        2,
                    ),
                ],
                vec![],
                Effect::search_and_or(
                    vec![
                        CardSource::Graveyard,
                        CardSource::HandOf(PlayerRef::Controller),
                        CardSource::Library,
                    ],
                    |from| Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from,
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .named("Altanak, the Thrice-Called"),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::ShuffleLibrary,
                        together: vec![],
                    },
                ),
                true,
            )
            .with_text("Exile this card and two other cards named Say Its Name from your graveyard: Search your graveyard, hand, and/or library for a card named Altanak, the Thrice-Called and put it onto the battlefield. If you search your library this way, shuffle. Activate only as a sorcery."),
        )
}
