use crate::helpers::*;
use crate::ids::RIPPLES_OF_UNDEATH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Ripples of Undeath: At the beginning of your first main phase, mill three cards. Then you may pay {1} and 3 life. If you do, put a card from among those cards into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RIPPLES_OF_UNDEATH, "Ripples of Undeath", "{1}{B}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                }
                .named("milled"),
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 3,
                    },
                    // Rule 701.17c: wherever the milled cards went, if it's
                    // public.
                    then: Some(Box::new(Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Those(Objects::named("milled")),
                        filter: ObjectFilter::in_zone(FilterZone::Any),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::Stay,
                        together: vec![],
                    })),
                    otherwise: None,
                },
            ]),
        )
        .with_text("At the beginning of your first main phase, mill three cards. Then you may pay {1} and 3 life. If you do, put a card from among those cards into your hand."),
    )
}
