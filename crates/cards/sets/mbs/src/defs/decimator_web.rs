use crate::helpers::*;
use crate::ids::DECIMATOR_WEB;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Decimator Web: {4}, {T}: Target opponent loses 2 life, gets a poison counter, then mills six cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DECIMATOR_WEB, "Decimator Web", "{4}").with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                lose(2, PlayerRef::Target(0)),
                Effect::poison_counters(PlayerRef::Target(0), 1),
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(6),
                },
            ]),
        )
        .with_text(
            "{4}, {T}: Target opponent loses 2 life, gets a poison counter, then mills six cards.",
        ),
    )
}
