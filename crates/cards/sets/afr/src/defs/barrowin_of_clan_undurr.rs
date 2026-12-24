use crate::ids::BARROWIN_OF_CLAN_UNDURR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Barrowin of Clan Undurr: When Barrowin enters, venture into the dungeon. (Enter the first room or advance to the next room.)
// Whenever Barrowin attacks, return up to one creature card with mana value 3 or less from your graveyard to the battlefield if you've completed a dungeon.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARROWIN_OF_CLAN_UNDURR,
        "Barrowin of Clan Undurr",
        "{2}{W}{B}",
        &["Dwarf", "Cleric"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::venture())
            .with_text("When Barrowin enters, venture into the dungeon."),
    )
    // Rule 309.7: "if you've completed a dungeon" is checked on
    // resolution. The card isn't targeted: it's chosen as the ability
    // resolves (rule 608.2d).
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::when(
                Condition::completed_dungeon(None),
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_graveyard()
                            .you_own()
                            .with_type(CardType::Creature)
                            .max_mana_value(3),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }.named("chosen"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ]),
            ),
        )
        .with_text("Whenever Barrowin attacks, return up to one creature card with mana value 3 or less from your graveyard to the battlefield if you've completed a dungeon."),
    )
}
