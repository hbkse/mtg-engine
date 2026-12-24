use crate::ids::HIT_IT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Hit It!: Creatures you control have haste.
// When this enchantment enters, reveal the top five cards of your library. Put a land card from among them onto the battlefield tapped and the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HIT_IT, "Hit It!", "{1}{R}{G}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().you_control(),
            ability: Box::new(Ability::Keyword(Keyword::Haste)),
        }))
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(5)),
                }),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(5),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    min: 1,
                    max: 1,
                    destination: CardDestination::BattlefieldTapped,
                    rest: RestDestination::Graveyard,
                    together: vec![],
                },
            ]))
            .with_text("When this enchantment enters, reveal the top five cards of your library. Put a land card from among them onto the battlefield tapped and the rest into your graveyard."),
        )
}
