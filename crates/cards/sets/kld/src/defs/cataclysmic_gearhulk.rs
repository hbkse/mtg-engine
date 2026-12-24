use crate::helpers::*;
use crate::ids::CATACLYSMIC_GEARHULK;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Cataclysmic Gearhulk: Vigilance
// When this creature enters, each player chooses an artifact, a creature, an enchantment, and a planeswalker from among the nonland permanents they control, then sacrifices the rest.
pub fn card() -> CardDefinition {
    // One choice per type, all joining the chosen set (a permanent of several
    // types may be chosen for each of them).
    let choose = |ty: CardType| Effect::ChooseObjects {
        chooser: PlayerRef::ThatPlayer,
        filter: nonland_permanent()
            .with_type(ty)
            .controlled_by_that_player(),
        count: Amount::Fixed(1),
        add_to_chosen: true,
        per_type: false,
        up_to: false,
        together: vec![],
    };
    CardDefinition::creature(
        CATACLYSMIC_GEARHULK,
        "Cataclysmic Gearhulk",
        "{3}{W}{W}",
        &["Construct"],
        4,
        5,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::seq(vec![
                    choose(CardType::Artifact),
                    choose(CardType::Creature),
                    choose(CardType::Enchantment),
                    choose(CardType::Planeswalker),
                ])),
            }.named("chosen"),
            Effect::sacrifice_by(
                Objects::Matching(nonland_permanent().other_than(Objects::named("chosen"))),
                PlayerRef::EachPlayer,
            ),
        ]))
        .with_text("When this creature enters, each player chooses an artifact, a creature, an enchantment, and a planeswalker from among the nonland permanents they control, then sacrifices the rest."),
    )
}
