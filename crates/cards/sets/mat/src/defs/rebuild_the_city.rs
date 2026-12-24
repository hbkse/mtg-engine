use crate::ids::REBUILD_THE_CITY;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rebuild the City: Choose target land. Create three tokens that are copies of it, except they're 3/3 creatures in addition to their other types and they have vigilance and menace. (They're affected by summoning sickness.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REBUILD_THE_CITY, "Rebuild the City", "{3}{B}{R}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        // Rules 707.2 / 707.9b: the exceptions are part of the copy.
        Effect::CreateTokenCopies {
            attached_to: None,
            tapped: false,
            of: Objects::Target(0),
            count: Amount::Fixed(3),
            extra: vec![
                Ability::Keyword(Keyword::Vigilance),
                Ability::Keyword(Keyword::Menace),
            ],
            extra_subtypes: vec![],
            player: None,
            except: CopyExceptions {
                add_types: vec![CardType::Creature],
                power_toughness: Some((3, 3)),
                ..Default::default()
            },
        },
    )
}
