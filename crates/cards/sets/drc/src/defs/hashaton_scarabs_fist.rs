use crate::helpers::*;
use crate::ids::HASHATON_SCARABS_FIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Hashaton, Scarab's Fist: Whenever you discard a creature card, you may pay {2}{U}. If you do, create a tapped token that's a copy of that card, except it's a 4/4 black Zombie.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HASHATON_SCARABS_FIST,
        "Hashaton, Scarab's Fist",
        "{W}{B}",
        &["Zombie", "Wizard"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::discarded(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature)),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{U}"),
                    life: 0,
                },
                // Rule 707.9b: not "in addition": black and Zombie replace
                // its colors and creature types.
                then: Some(Box::new(Effect::CreateTokenCopies { attached_to: None,
                    tapped: true,
                    of: Objects::Triggering,
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: CopyExceptions {
                        power_toughness: Some((4, 4)),
                        set_colors: Some(vec![Color::Black]),
                        set_subtypes: Some(vec!["Zombie".into()]),
                        ..Default::default()
                    },
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever you discard a creature card, you may pay {2}{U}. If you do, create a tapped token that's a copy of that card, except it's a 4/4 black Zombie."),
    )
}
