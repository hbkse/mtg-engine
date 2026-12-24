use crate::ids::RITE_OF_REPLICATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rite of Replication: Kicker {5}. Create a token that's a copy of target creature. If this spell was kicked, create five of those tokens instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RITE_OF_REPLICATION, "Rite of Replication", "{2}{U}{U}")
        .with_ability(Ability::kicker("{5}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::if_else(
                Condition::Kicked,
                Effect::CreateTokenCopies {
                    attached_to: None,
                    tapped: false,
                    of: Objects::Target(0),
                    count: Amount::Fixed(5),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                },
                Effect::CreateTokenCopies {
                    attached_to: None,
                    tapped: false,
                    of: Objects::Target(0),
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                },
            ),
        )
}
