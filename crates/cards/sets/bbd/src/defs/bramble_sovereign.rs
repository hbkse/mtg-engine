use crate::helpers::cost;
use crate::ids::BRAMBLE_SOVEREIGN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost, That};
use mtg_engine_core::target::ObjectFilter;

// Bramble Sovereign: Whenever another nontoken creature enters, you may pay {1}{G}. If you do, that creature's controller creates a token that's a copy of that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAMBLE_SOVEREIGN,
        "Bramble Sovereign",
        "{2}{G}{G}",
        &["Dryad"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().token(false).other()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{G}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::CreateTokenCopies {
                    of: Objects::Triggering,
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: Some(PlayerRef::ControllerOf(That::Triggering)),
                    except: Default::default(),
                    attached_to: None,
                    tapped: false,
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever another nontoken creature enters, you may pay {1}{G}. If you do, that creature's controller creates a token that's a copy of that creature."),
    )
}
