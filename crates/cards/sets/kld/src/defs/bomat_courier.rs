use crate::helpers::*;
use crate::ids::BOMAT_COURIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Bomat Courier: Haste
// Whenever this creature attacks, exile the top card of your library face down. (You can't look at it.)
// {R}, Discard your hand, Sacrifice this creature: Put all cards exiled with this creature into their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOMAT_COURIER, "Bomat Courier", "{1}", &["Construct"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::ExileFaceDownWithSource(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }),
            )
            .with_text("Whenever this creature attacks, exile the top card of your library face down. (You can't look at it.)"),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{R}"), Cost::DiscardHand, Cost::SacrificeThis],
                vec![],
                Effect::ReturnToHand(Objects::ExiledWithThis),
            )
            .with_text("{R}, Discard your hand, Sacrifice this creature: Put all cards exiled with this creature into their owners' hands."),
        )
}
