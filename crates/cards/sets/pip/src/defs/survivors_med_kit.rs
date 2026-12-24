use crate::helpers::*;
use crate::ids::SURVIVORS_MED_KIT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Survivor's Med Kit: {1}, {T}: Choose one that hasn't been chosen —
// • Stimpak — Draw a card.
// • Fancy Lads Snack Cakes — Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// • RadAway — Target player loses all rad counters. Sacrifice this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SURVIVORS_MED_KIT, "Survivor's Med Kit", "{1}").with_ability(
        // Rules 700.2 / 700.2a: the mode is chosen as it's activated, never one
        // chosen for this object before.
        Ability::Activated(ActivatedAbility {
            modes: vec![
                SpellMode::new(vec![], Effect::draw(1)),
                SpellMode::new(
                    vec![],
                    Effect::create_tokens(token("pip", token_ids::FOOD), 1),
                ),
                SpellMode::new(
                    vec![TargetSpec::player()],
                    Effect::seq(vec![
                        Effect::RemovePlayerCounters {
                            player: PlayerRef::Target(0),
                            counter: CounterKind::rad(),
                            count: Amount::rad_counters(PlayerRef::Target(0)),
                        },
                        Effect::sacrifice(Objects::This),
                    ]),
                ),
            ],
            ..ActivatedAbility::new(vec![mana("{1}"), Cost::Tap], vec![], Effect::seq(vec![]))
        })
        .modes_once()
        .with_text("{1}, {T}: Choose one that hasn't been chosen —"),
    )
}
