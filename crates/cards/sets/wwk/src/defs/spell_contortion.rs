use crate::ids::SPELL_CONTORTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spell Contortion: Multikicker {1}{U} (You may pay an additional {1}{U} any number of times as you cast this spell.)
// Counter target spell unless its controller pays {2}. Draw a card for each time Spell Contortion was kicked.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPELL_CONTORTION, "Spell Contortion", "{2}{U}")
        .with_ability(Ability::multikicker("{1}{U}"))
        .spell(
            vec![TargetSpec::spell()],
            Effect::seq(vec![
                Effect::PayOrElse {
                    payer: PlayerRef::ControllerOfTarget(0),
                    cost: ResolutionCost::ManaAmount {
                        amount: Amount::Fixed(2),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::counter(0))),
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::TimesKicked,
                    },
                },
            ]),
        )
}
