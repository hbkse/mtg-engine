use crate::helpers::*;
use crate::ids::BOTTLE_OF_SULEIMAN;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Bottle of Suleiman: {1}, Sacrifice this artifact: Flip a coin. If you win the flip, create a 5/5 colorless Djinn artifact creature token with flying. If you lose the flip, this artifact deals 5 damage to you.
pub fn card() -> CardDefinition {
    // No Scryfall token set prints this Djinn: defined here.
    let djinn = CardDefinition::creature_token("Djinn", &[], &["Djinn"], 5, 5)
        .also_type(Artifact)
        .with_keywords(&[Flying]);
    CardDefinition::artifact(BOTTLE_OF_SULEIMAN, "Bottle of Suleiman", "{4}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeThis],
            vec![],
            // Rule 705.2.
            Effect::flip_coin(
                Some(Effect::create_tokens(djinn, 1)),
                Some(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Fixed(5),
                }),
            ),
        )
        .with_text("{1}, Sacrifice this artifact: Flip a coin. If you win the flip, create a 5/5 colorless Djinn artifact creature token with flying. If you lose the flip, this artifact deals 5 damage to you."),
    )
}
