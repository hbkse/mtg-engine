use crate::helpers::*;
use crate::ids::KALITAS_TRAITOR_OF_GHET;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Instead, Keyword, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Kalitas, Traitor of Ghet: Lifelink
// If a nontoken creature an opponent controls would die, instead exile that card and create a 2/2 black Zombie creature token.
// {2}{B}, Sacrifice another Vampire or Zombie: Put two +1/+1 counters on Kalitas.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KALITAS_TRAITOR_OF_GHET,
        "Kalitas, Traitor of Ghet",
        "{2}{B}{B}",
        &["Vampire", "Warrior"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::creature().opponent_controls().token(false),
        },
        instead: Instead::ExileWithSource(Some(Box::new(Effect::create_tokens(
            token("ogw", token_ids::ZOMBIE_2_2_BLACK),
            1,
        )))),
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{B}"),
                Cost::sacrifice_permanents(
                    ObjectFilter::permanent()
                        .subtype("Vampire")
                        .subtype("Zombie")
                        .you_control()
                        .other(),
                    1,
                    vec![],
                ),
            ],
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 2),
        )
        .with_text(
            "{2}{B}, Sacrifice another Vampire or Zombie: Put two +1/+1 counters on Kalitas.",
        ),
    )
}
