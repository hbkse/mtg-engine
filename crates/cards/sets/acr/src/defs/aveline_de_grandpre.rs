use crate::helpers::*;
use crate::ids::AVELINE_DE_GRANDPRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Aveline de Grandpré: Deathtouch
// Whenever a creature you control with deathtouch deals combat damage to a player, put that many +1/+1 counters on that creature.
// Disguise {B}{G} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(AVELINE_DE_GRANDPRE, "Aveline de Grandpré", "{2}{G}{G}", &["Human", "Assassin"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    creatures_you_control().with_keyword(Keyword::Deathtouch),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::PutCounters {
                    on: Objects::Triggering,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::EventAmount,
                },
            )
            .with_text("Whenever a creature you control with deathtouch deals combat damage to a player, put that many +1/+1 counters on that creature."),
        )
        .with_ability(Ability::disguise("{B}{G}"))
}
