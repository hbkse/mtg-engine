use crate::helpers::*;
use crate::ids::MUADDIB_PROPHET_FORETOLD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Muad'Dib, Prophet Foretold: You may look at the top card of your library any time.
// Landfall — Whenever a land you control enters, you may mill a card.
// Delirium — As long as there are four or more card types among cards in your graveyard, you may play the top card of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUADDIB_PROPHET_FORETOLD,
        "Muad'Dib, Prophet Foretold",
        "{G}{U}{R}",
        &["Human", "Noble", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                }),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, you may mill a card."),
    )
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .top_of_library(),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: Some(delirium()),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
