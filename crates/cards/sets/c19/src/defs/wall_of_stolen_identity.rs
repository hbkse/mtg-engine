use crate::helpers::*;
use crate::ids::WALL_OF_STOLEN_IDENTITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wall of Stolen Identity: You may have this creature enter as a copy of any creature on the battlefield, except it's a Wall in addition to its other types and has defender. When you do, tap the copied creature and it doesn't untap during its controller's untap step for as long as you control this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_STOLEN_IDENTITY,
        "Wall of Stolen Identity",
        "{3}{U}",
        &["Shapeshifter", "Wall"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions {
            add_subtypes: strings(&["Wall"]),
            add_abilities: vec![Ability::Keyword(Keyword::Defender)],
            ..Default::default()
        },
        // Rule 603.12: a reflexive trigger, about the copied creature.
        then: Some(Box::new(Effect::seq(vec![
            Effect::Tap(Objects::Triggering),
            // Rule 611.2b: the effect lasts while you control this creature.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::YouControlSource,
                effect: Box::new(Effect::restrict(
                    Objects::Triggering,
                    Restriction::DoesntUntap,
                )),
            },
        ]))),
    }))
}
