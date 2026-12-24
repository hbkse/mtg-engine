use crate::ids::YUSRI_FORTUNES_FLAME;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Yusri, Fortune's Flame: Flying
// Whenever Yusri attacks, choose a number between 1 and 5. Flip that many coins. For each flip you win, draw a card. For each flip you lose, Yusri deals 2 damage to you. If you won five flips this way, you may cast spells from your hand this turn without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(YUSRI_FORTUNES_FLAME, "Yusri, Fortune's Flame", "{1}{U}{R}", &["Efreet"], 2, 3)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_attacks(Effect::seq(vec![
                Effect::ChooseNumber {
                    min: 1,
                    max: Some(Amount::Fixed(5)),
                },
                Effect::flip_and_call_coins(Amount::ChosenNumber).named("won"),
                Effect::DrawCards { player: PlayerRef::Controller, count: Amount::named("won") },
                Effect::Repeat {
                    times: Amount::Minus(
                        Box::new(Amount::ChosenNumber),
                        Box::new(Amount::named("won")),
                    ),
                    effect: Box::new(Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::Controller),
                        amount: Amount::Fixed(2),
                    }),
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("won"),
                        n: 5,
                    },
                    // Rules 118.9 / 601.3: cards drawn later this turn too.
                    Effect::grant_player_abilities(vec![Ability::Static(
                        StaticAbility::cast_without_paying_mana_cost(
                            ObjectFilter::spell().cast_from_hand(),
                            Who::You,
                        ),
                    )]),
                ),
            ]))
            .with_text("Whenever Yusri attacks, choose a number between 1 and 5. Flip that many coins. For each flip you win, draw a card. For each flip you lose, Yusri deals 2 damage to you. If you won five flips this way, you may cast spells from your hand this turn without paying their mana costs."),
        )
}
