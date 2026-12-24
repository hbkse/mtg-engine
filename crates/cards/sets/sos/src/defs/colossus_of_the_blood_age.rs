use crate::ids::COLOSSUS_OF_THE_BLOOD_AGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Colossus of the Blood Age: When this creature enters, it deals 3 damage to each opponent and you gain 3 life.
// When this creature dies, discard any number of cards, then draw that many cards plus one.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COLOSSUS_OF_THE_BLOOD_AGE, "Colossus of the Blood Age", "{4}{R}{W}")
        .also_type(Creature)
        .with_subtypes(&["Construct"])
        .with_pt(6, 6)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: Amount::Fixed(3),
                },
                Effect::gain_life(3),
            ]))
            .with_text("When this creature enters, it deals 3 damage to each opponent and you gain 3 life."),
        )
        .with_ability(
            Ability::when_dies(Effect::seq(vec![
                Effect::DiscardAnyNumber {
                    player: PlayerRef::Controller,
                    max: None,
                }.named("discarded"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Plus(Box::new(Amount::named("discarded")), 1),
                },
            ]))
            .with_text("When this creature dies, discard any number of cards, then draw that many cards plus one."),
        )
}
