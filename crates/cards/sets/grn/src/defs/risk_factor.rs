use crate::ids::RISK_FACTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Risk Factor: Target opponent may have Risk Factor deal 4 damage to them. If that player doesn't, you draw three cards.
// Jump-start (You may cast this card from your graveyard by discarding a card in addition to paying its other costs. Then exile this card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(RISK_FACTOR, "Risk Factor", "{2}{R}")
        .with_ability(Ability::jump_start())
        .spell(
            vec![TargetSpec::opponent()],
            // Rule 608.2d: the opponent makes the choice as it resolves.
            Effect::ChosenBy {
                chooser: PlayerRef::Target(0),
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::Target(0)),
                        amount: Amount::Fixed(4),
                    },
                    Effect::draw(3),
                ])),
            },
        )
}
