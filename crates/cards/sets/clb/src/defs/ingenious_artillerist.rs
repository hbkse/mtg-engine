use crate::ids::INGENIOUS_ARTILLERIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Ingenious Artillerist: Whenever one or more artifacts you control enter, this creature deals that much damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INGENIOUS_ARTILLERIST, "Ingenious Artillerist", "{2}{R}", &["Human", "Artificer"], 3, 1)
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: one trigger for those that enter together.
            Trigger::OneOrMore(EventFilter::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            )),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever one or more artifacts you control enter, this creature deals that much damage to each opponent."),
    )
}
