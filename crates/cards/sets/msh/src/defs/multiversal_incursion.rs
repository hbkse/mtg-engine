use crate::ids::MULTIVERSAL_INCURSION;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Multiversal Incursion: For each nontoken creature you control, create a token that's a copy of that creature, except it isn't legendary.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MULTIVERSAL_INCURSION, "Multiversal Incursion", "{5}{U}{U}").spell(
        vec![],
        // Rule 707.9b: the copies' exception.
        Effect::CreateTokenCopies {
            attached_to: None,
            of: Objects::Matching(ObjectFilter::creature().you_control().token(false)),
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            tapped: false,
            except: CopyExceptions {
                not_legendary: true,
                ..Default::default()
            },
        },
    )
}
