use crate::helpers::*;
use crate::ids::SEARCH_FOR_AZCANTA_AZCANTA_THE_SUNKEN_RUIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Search for Azcanta: At the beginning of your upkeep, surveil 1. Then if you have seven or more cards in your graveyard, you may transform Search for Azcanta. (Look at the top card of your library. You may put that card into your graveyard.)
// // Azcanta, the Sunken Ruin: (Transforms from Search for Azcanta.)
// {T}: Add {U}.
// {2}{U}, {T}: Look at the top four cards of your library. You may reveal a noncreature, nonland card from among them and put it into your hand. Put the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        SEARCH_FOR_AZCANTA_AZCANTA_THE_SUNKEN_RUIN,
        "Search for Azcanta",
        "{1}{U}",
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::surveil(1),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(ObjectFilter::card_in_graveyard().you_control()),
                            what: Aggregate::Count,
                        },
                        n: 7,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::Transform(Objects::This)),
                    },
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, surveil 1. Then if you have seven or more cards in your graveyard, you may transform Search for Azcanta."),
    )
    .with_back_face(
        CardDefinition::land(
            SEARCH_FOR_AZCANTA_AZCANTA_THE_SUNKEN_RUIN,
            "Azcanta, the Sunken Ruin",
        )
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{U}"), Cost::Tap],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(4),
                    filter: ObjectFilter::card_in_library()
                        .not_type(CardType::Creature)
                        .not_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                },
            )
            .with_text("{2}{U}, {T}: Look at the top four cards of your library. You may reveal a noncreature, nonland card from among them and put it into your hand. Put the rest on the bottom of your library in any order."),
        ),
    )
}
