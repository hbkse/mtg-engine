use crate::helpers::*;
use crate::ids::BLOODLINE_NECROMANCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Bloodline Necromancer: Lifelink
// When this creature enters, you may return target Vampire or Wizard creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODLINE_NECROMANCER,
        "Bloodline Necromancer",
        "{4}{B}",
        &["Vampire", "Wizard"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().subtype("Vampire").subtype("Wizard"),
            )],
            Effect::Optional {
                effect: Box::new(Effect::put_onto_battlefield(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may return target Vampire or Wizard creature card from your graveyard to the battlefield."),
    )
}
