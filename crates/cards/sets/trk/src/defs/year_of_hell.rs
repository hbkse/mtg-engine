use crate::ids::YEAR_OF_HELL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Year of Hell: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II, III — Each player draws a card. This Saga deals 2 damage to each player.
pub fn card() -> CardDefinition {
    CardDefinition::saga(YEAR_OF_HELL, "Year of Hell", "{1}{U}{R}").with_ability(
        Ability::chapter(
            &[1, 2, 3],
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(1),
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachPlayer),
                    amount: Amount::Fixed(2),
                },
            ]),
        )
        .with_text(
            "I, II, III — Each player draws a card. This Saga deals 2 damage to each player.",
        ),
    )
}
