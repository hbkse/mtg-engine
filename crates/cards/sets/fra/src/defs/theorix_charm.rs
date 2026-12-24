use crate::ids::THEORIX_CHARM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::TargetSpec;

// Theorix Charm: Choose one — • Counter target noncreature spell unless its controller pays {2}. • Target creature gets -2/-2 until end of turn. • Mill three cards, then draw a card. (To mill three cards, put the top three cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(THEORIX_CHARM, "Theorix Charm", "{U}{B}").modal(vec![
        (
            vec![TargetSpec::noncreature_spell()],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: ManaCost::parse("{2}").unwrap(),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        ),
        (vec![TargetSpec::creature()], Effect::pump(0, -2, -2)),
        (
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
                Effect::draw(1),
            ]),
        ),
    ])
}
