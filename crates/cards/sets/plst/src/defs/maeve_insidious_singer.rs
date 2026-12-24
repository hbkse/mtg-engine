use crate::helpers::*;
use crate::ids::MAEVE_INSIDIOUS_SINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Maeve, Insidious Singer: {2}{U}: Goad target creature. Whenever that creature attacks one of your opponents this turn, you draw a card. (A goaded creature attacks each combat if able and attacks a player other than you if able, until your next turn.)
pub fn card() -> CardDefinition {
    // "That creature" is fixed as the delayed trigger is created (603.7c).
    let that_creature = ObjectFilter::creature().with(Predicate::IsTarget(0));
    CardDefinition::creature(MAEVE_INSIDIOUS_SINGER, "Maeve, Insidious Singer", "{2}{U}{U}", &["Siren"], 3, 4)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{2}{U}")],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::goad(Objects::Target(0)),
                    Effect::delayed(
                        DelayedAt::WheneverThisTurn(Box::new(Trigger::attacks(
                            that_creature.attacking_player(ControllerFilter::Opponent),
                        ))),
                        Effect::draw(1),
                    ),
                ]),
            )
            .with_text("{2}{U}: Goad target creature. Whenever that creature attacks one of your opponents this turn, you draw a card."),
        )
}
