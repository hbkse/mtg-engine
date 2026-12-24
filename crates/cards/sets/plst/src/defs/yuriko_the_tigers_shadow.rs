use crate::helpers::*;
use crate::ids::YURIKO_THE_TIGERS_SHADOW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Yuriko, the Tiger's Shadow: Commander ninjutsu {U}{B} ({U}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand or the command zone tapped and attacking.)
// Whenever a Ninja you control deals combat damage to a player, reveal the top card of your library and put that card into your hand. Each opponent loses life equal to that card's mana value.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        YURIKO_THE_TIGERS_SHADOW,
        "Yuriko, the Tiger's Shadow",
        "{1}{U}{B}",
        &["Human", "Ninja"],
        1,
        3,
    )
    .legendary()
    .with_ability(Ability::commander_ninjutsu("{U}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent().subtype("Ninja").you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::ReturnToHand(top()).named("returned"),
                // The card in hand is the new object it became (rule 400.7).
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::Quantity {
                        of: Objects::named("returned"),
                        what: Quantity::ManaValue,
                    },
                },
            ]),
        ).with_text("Whenever a Ninja you control deals combat damage to a player, reveal the top card of your library and put that card into your hand. Each opponent loses life equal to that card's mana value."),
    )
}
