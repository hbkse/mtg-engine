use crate::ids::ENSNARED_BY_THE_MARA;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, DamageTo, Effect, ExileUntil, Objects, PlayerRef,
};
use mtg_engine_core::target::ObjectFilter;

// Ensnared by the Mara: Each opponent faces a villainous choice — They exile cards from the top of their library until they exile a nonland card, then you may cast that card without paying its mana cost, or that player exiles the top four cards of their library and Ensnared by the Mara deals damage equal to the total mana value of those exiled cards to that player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENSNARED_BY_THE_MARA, "Ensnared by the Mara", "{2}{R}{R}").spell(
        vec![],
        Effect::faces_villainous_choice(
            PlayerRef::EachOpponent,
            [
                (
                    "They exile cards from the top of their library until they exile a nonland card, then you may cast that card without paying its mana cost",
                    Effect::seq(vec![
                        Effect::ExileFromTopUntil {
                            player: PlayerRef::ThatPlayer,
                            until: ExileUntil::Matching(
                                ObjectFilter::card_in_exile().not_type(CardType::Land),
                            ),
                            with_source: false,
                        }
                        .named("exiled"),
                        Effect::may_cast(
                            Objects::Matching(
                                ObjectFilter::card_in_exile()
                                    .not_type(CardType::Land)
                                    .among(Objects::named("exiled")),
                            ),
                            true,
                        ),
                    ]),
                ),
                (
                    "That player exiles the top four cards of their library and Ensnared by the Mara deals damage equal to the total mana value of those exiled cards to that player",
                    Effect::seq(vec![
                        Effect::exile(Objects::TopOfLibrary {
                            of: PlayerRef::ThatPlayer,
                            count: Box::new(Amount::Fixed(4)),
                        })
                        .named("exiled"),
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::ThatPlayer),
                            amount: Amount::Aggregate {
                                over: Objects::named("exiled"),
                                what: Aggregate::TotalManaValue,
                            },
                        },
                    ]),
                ),
            ],
        ),
    )
}
