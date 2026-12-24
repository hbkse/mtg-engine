use crate::helpers::*;
use crate::ids::NIKARA_LAIR_SCAVENGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Nikara, Lair Scavenger: Partner with Yannik, Scavenging Sentinel (When this creature enters, target player may put Yannik into their hand from their library, then shuffle.)
// Menace
// Whenever another creature you control leaves the battlefield, if it had one or more counters on it, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIKARA_LAIR_SCAVENGER, "Nikara, Lair Scavenger", "{2}{B}", &["Human", "Cleric"], 2, 2)
        .legendary()
        .partner_with("Yannik, Scavenging Sentinel")
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            // "If it had one or more counters on it": judged as it last
            // existed on the battlefield (rule 603.10a), which can't change
            // before the ability resolves.
            Ability::triggered(
                Trigger::leaves_battlefield(creatures_you_control().other().with_any_counter()),
                vec![],
                Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
            )
            .with_text("Whenever another creature you control leaves the battlefield, if it had one or more counters on it, you draw a card and you lose 1 life."),
        )
}
