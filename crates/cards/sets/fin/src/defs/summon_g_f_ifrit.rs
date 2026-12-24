use crate::ids::SUMMON_G_F_IFRIT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaType::Red;

// Summon: G.F. Ifrit: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I, II — You may discard a card. If you do, draw a card.
// III, IV — Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::saga(SUMMON_G_F_IFRIT, "Summon: G.F. Ifrit", "{2}{R}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Demon"])
        .with_pt(3, 2)
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Discard { count: 1 },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("I, II — You may discard a card. If you do, draw a card."),
        )
        .with_ability(
            Ability::chapter(
                &[3, 4],
                vec![],
                Effect::produce(ManaProduce::Fixed(vec![Red])),
            )
            .with_text("III, IV — Add {R}."),
        )
}
