use crate::helpers::*;
use crate::ids::DEEP_SPAWN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Deep Spawn: Trample
// At the beginning of your upkeep, sacrifice this creature unless you mill two cards.
// {U}: This creature gains shroud until end of turn and doesn't untap during your next untap step. Tap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEEP_SPAWN, "Deep Spawn", "{5}{U}{U}{U}", &["Homarid"], 6, 6)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Perform {
                        effect: Box::new(Effect::Mill {
                            player: PlayerRef::Controller,
                            count: Amount::Fixed(2),
                        }),
                        payable: Some(control_at_least(
                            ObjectFilter::card_in_library().you_own(),
                            2,
                        )),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text("At the beginning of your upkeep, sacrifice this creature unless you mill two cards."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{U}")],
                vec![],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::This, Keyword::Shroud),
                    Effect::doesnt_untap_during_next_untap_step(
                        Objects::This,
                        Some(PlayerRef::Controller),
                    ),
                    Effect::Tap(Objects::This),
                ]),
            )
            .with_text("{U}: This creature gains shroud until end of turn and doesn't untap during your next untap step. Tap this creature."),
        )
}
