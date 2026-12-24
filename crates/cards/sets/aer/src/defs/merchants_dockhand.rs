use crate::helpers::*;
use crate::ids::MERCHANTS_DOCKHAND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Merchant's Dockhand: {3}{U}, {T}, Tap X untapped artifacts you control: Look at the top X cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MERCHANTS_DOCKHAND, "Merchant's Dockhand", "{1}", &["Construct"], 1, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{3}{U}"),
                    Cost::Tap,
                    Cost::TapXMatching(ObjectFilter::permanent().with_type(CardType::Artifact).you_control()),
                ],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::X),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                },
            )
            .with_text("{3}{U}, {T}, Tap X untapped artifacts you control: Look at the top X cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order."),
        )
}
