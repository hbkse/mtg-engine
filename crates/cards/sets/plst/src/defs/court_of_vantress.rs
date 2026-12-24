use crate::helpers::*;
use crate::ids::COURT_OF_VANTRESS;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COURT_OF_VANTRESS, "Court of Vantress", "{2}{U}{U}")
        .with_ability(
            Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
                .with_text("When this enchantment enters, you become the monarch."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::object(artifact_or_enchantment().other())
                    .up_to(Amount::Fixed(1))],
                Effect::if_else(
                    Condition::you_are_the_monarch(),
                    Effect::Optional {
                        effect: Box::new(Effect::CreateTokenCopies {
                            of: Objects::Target(0),
                            count: Amount::Fixed(1),
                            extra: vec![],
                            extra_subtypes: vec![],
                            player: None,
                            except: CopyExceptions::default(),
                            tapped: false,
 attached_to: None,
}),
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::BecomeCopy {
                            what: Objects::This,
                            of: Objects::Target(0),
                            except: CopyExceptions::default(),
                            keep_this_ability: true,
                            until_end_of_turn: false,
                        }),
                    },
                ),
            )
            .with_text("At the beginning of your upkeep, choose up to one other target enchantment or artifact. If you're the monarch, you may create a token that's a copy of it. If you're not the monarch, you may have this enchantment become a copy of it, except it has this ability."),
        )
}
