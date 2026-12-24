use crate::ids::LAMPLIGHT_PHOENIX;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Lamplight Phoenix: Flying
// When this creature dies, you may exile it and collect evidence 4. If you do, return this card to the battlefield tapped. (To collect evidence 4, exile cards with total mana value 4 or greater from your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAMPLIGHT_PHOENIX,
        "Lamplight Phoenix",
        "{1}{R}{R}",
        &["Phoenix"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 118.12: both costs or neither; the card can't be its own
        // evidence, and once it has left the graveyard it can't be paid.
        // Rule 400.7j: "this card" is then the card in exile.
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::exile_and_collect_evidence(Objects::This, 4),
                then: Some(Box::new(Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                })),
                otherwise: None,
            },
        )
        .with_text("When this creature dies, you may exile it and collect evidence 4. If you do, return this card to the battlefield tapped."),
    )
}
