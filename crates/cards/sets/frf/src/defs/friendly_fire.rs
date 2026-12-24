use crate::ids::FRIENDLY_FIRE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Friendly Fire: Target creature's controller reveals a card at random from their hand. Friendly Fire deals damage to that creature and that player equal to the revealed card's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FRIENDLY_FIRE, "Friendly Fire", "{3}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::ForEachPlayer {
            players: PlayerRef::ControllerOfTarget(0),
            effect: Box::new(Effect::seq(vec![
                Effect::ChooseAtRandom {
                    among: Objects::Matching(
                        ObjectFilter::card_in_hand().controlled_by(ControllerFilter::ThatPlayer),
                    ),
                    filter: ObjectFilter::card_in_hand(),
                    count: 1,
                }
                .named("chosen"),
                // Rule 701.20a.
                Effect::Reveal(Objects::named("chosen")).named("revealed"),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::named("revealed"),
                        what: Quantity::ManaValue,
                    },
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ThatPlayer),
                    amount: Amount::Quantity {
                        of: Objects::named("revealed"),
                        what: Quantity::ManaValue,
                    },
                },
            ])),
        },
    )
}
