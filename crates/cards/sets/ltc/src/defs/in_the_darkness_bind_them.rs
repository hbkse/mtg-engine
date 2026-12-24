use crate::helpers::*;
use crate::ids::IN_THE_DARKNESS_BIND_THEM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// In the Darkness Bind Them: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I, II, III — Create a 3/3 black Wraith creature token with menace. The Ring tempts you.
// IV — For each opponent, gain control of up to one target creature that player controls until end of turn. Untap those creatures. They gain haste until end of turn. The Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        IN_THE_DARKNESS_BIND_THEM,
        "In the Darkness Bind Them",
        "{2}{U}{B}{R}",
    )
    .with_ability(
        Ability::chapter(
            &[1, 2, 3],
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("ltc", token_ids::WRAITH), 1),
                Effect::ring_tempts_you(),
            ]),
        )
        .with_text("I, II, III — Create a 3/3 black Wraith creature token with menace. The Ring tempts you."),
    )
    .with_ability(
        Ability::chapter(
            &[4],
            vec![TargetSpec::object(opponents_creature()).up_to(Amount::Fixed(1))],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                Effect::ring_tempts_you(),
            ]),
        )
        .with_text("IV — For each opponent, gain control of up to one target creature that player controls until end of turn. Untap those creatures. They gain haste until end of turn. The Ring tempts you."),
    )
}
