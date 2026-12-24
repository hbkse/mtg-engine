use crate::ids::EXPLORERS_SCOPE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Explorer's Scope: Whenever equipped creature attacks, look at the top card of your library. If it's a land card, you may put it onto the battlefield tapped.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::equipment(EXPLORERS_SCOPE, "Explorer's Scope", "{1}", "{1}").with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            Effect::seq(vec![
                Effect::LookAt {
                    what: top(),
                    player: PlayerRef::Controller,
                },
                Effect::when(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::PutOntoBattlefield {
                            what: top(),
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: true,
                            counters: vec![],
                        }),
                    },
                ),
            ]),
        )
        .with_text("Whenever equipped creature attacks, look at the top card of your library. If it's a land card, you may put it onto the battlefield tapped."),
    )
}
