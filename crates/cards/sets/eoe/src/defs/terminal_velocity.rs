use crate::ids::TERMINAL_VELOCITY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, DamageTo, Effect, Objects, PlayerRef, Quantity,
    RestDestination,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Terminal Velocity: You may put an artifact or creature card from your hand onto the battlefield. That permanent gains haste, "When this permanent leaves the battlefield, it deals damage equal to its mana value to each creature," and "At the beginning of your end step, sacrifice this permanent."
pub fn card() -> CardDefinition {
    // No duration: the permanent keeps them while it stays on the
    // battlefield (rule 611.2a).
    let gains = |ability: Ability| Effect::Continuous {
        what: Objects::named("taken"),
        kind: ContinuousEffectKind::GainAbility(Box::new(ability)),
        until_end_of_turn: false,
    };
    CardDefinition::sorcery(TERMINAL_VELOCITY, "Terminal Velocity", "{4}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand()
                    .any_type(&[CardType::Artifact, CardType::Creature]),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            }.named("taken"),
            gains(Ability::Keyword(Keyword::Haste)),
            gains(
                Ability::triggered(
                    Trigger::this_leaves(),
                    vec![],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Each(ObjectFilter::creature()),
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::ManaValue,
                        },
                    },
                )
                .with_text("When this permanent leaves the battlefield, it deals damage equal to its mana value to each creature"),
            ),
            gains(
                Ability::triggered(Trigger::your_end_step(), vec![], Effect::sacrifice(Objects::This))
                    .with_text("At the beginning of your end step, sacrifice this permanent."),
            ),
        ]),
    )
}
