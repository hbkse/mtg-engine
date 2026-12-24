use crate::ids::THE_KEY_TO_THE_VAULT;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// The Key to the Vault: Whenever equipped creature deals combat damage to a player, look at that many cards from the top of your library. You may exile a nonland card from among them. Put the rest on the bottom of your library in a random order. You may cast the exiled card without paying its mana cost.
// Equip {2}{U}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(THE_KEY_TO_THE_VAULT, "The Key to the Vault", "{1}{U}", "{2}{U}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibraryAmount(Amount::EventAmount),
                        filter: ObjectFilter::card_in_library().not_type(CardType::Land),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Exile,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        together: vec![],
                    }.named("taken"),
                    Effect::CastIfAble {
less: 0,
                        what: Objects::named("taken"),
                        player: PlayerRef::Controller,
                        free: true,
                        optional: true,
                        exiled_instead_of_graveyard: false,
                        cost: None,
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        spell_max_mana_value: None,
                        spells: None,
                    },
                ]),
            )
            .with_text("Whenever equipped creature deals combat damage to a player, look at that many cards from the top of your library. You may exile a nonland card from among them. Put the rest on the bottom of your library in a random order. You may cast the exiled card without paying its mana cost."),
        )
}
