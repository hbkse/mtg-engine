use crate::ids::HORDE_AMBUSHER;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::*;
use mtg_engine_core::state::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Horde Ambusher: Whenever this creature blocks, it deals 1 damage to you.
// Morph—Reveal a red card in your hand. (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HORDE_AMBUSHER,
        "Horde Ambusher",
        "{1}{R}",
        &["Human", "Berserker"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            // Rule 509.3a: once, however many creatures it blocks.
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature blocks, it deals 1 damage to you."),
    )
    // Rules 702.37a, 701.20a.
    .with_ability(Ability::morph_reveal(
        ObjectFilter::card_in_hand().color(Color::Red),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("When this creature is turned face up, target creature can't block this turn."),
    )
}
